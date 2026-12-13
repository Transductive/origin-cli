use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
};

use crate::contract::{EntryKind, Revision, valid_id, valid_path};
use anyhow::{Context, Result, bail, ensure};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{accepted, http_url};

#[derive(Deserialize, Serialize, PartialEq)]
struct Receipt {
    model: String,
    revision: String,
    files: Vec<InstalledFile>,
}

#[derive(Deserialize, Serialize, PartialEq)]
struct InstalledFile {
    path: String,
    bytes: u64,
    sha256: String,
}

pub fn library(path: Option<PathBuf>) -> Result<PathBuf> {
    path.or_else(|| dirs::data_local_dir().map(|dir| dir.join("Origin")))
        .context("could not locate a local data directory; set ORIGIN_HOME or use --home")
}

/// Copy and verify in one pass so transfer size never dictates RAM usage.
pub fn verify_copy(
    mut source: impl Read,
    mut target: impl Write,
    bytes: u64,
    checksum: &str,
) -> Result<()> {
    let mut hasher = Sha256::new();
    let mut length = 0u64;
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let count = source.read(&mut chunk)?;
        if count == 0 {
            break;
        }
        length += count as u64;
        ensure!(length <= bytes, "file exceeds the declared {bytes} bytes");
        hasher.update(&chunk[..count]);
        target.write_all(&chunk[..count])?;
    }
    ensure!(length == bytes, "expected {bytes} bytes, received {length}");
    ensure!(
        hex::encode(hasher.finalize()).eq_ignore_ascii_case(checksum),
        "SHA-256 mismatch"
    );
    target.flush()?;
    Ok(())
}

fn installed_receipt(dir: &Path) -> Result<Receipt> {
    let path = dir.join("receipt.json");
    serde_json::from_reader(BufReader::new(File::open(&path)?))
        .with_context(|| format!("could not read {}", path.display()))
}

fn verify_existing(dir: &Path, expected: &Receipt) -> Result<()> {
    ensure!(
        installed_receipt(dir)? == *expected,
        "local revision differs from registry manifest"
    );
    for file in &expected.files {
        let source = File::open(dir.join("files").join(&file.path))?;
        verify_copy(source, std::io::sink(), file.bytes, &file.sha256)
            .with_context(|| format!("could not verify installed file {}", file.path))?;
    }
    Ok(())
}

fn receipt(model: &str, revision: &Revision) -> Result<Receipt> {
    ensure!(
        valid_id(model) && valid_id(&revision.id),
        "invalid model or revision ID"
    );
    ensure!(!revision.files.is_empty(), "revision has no artifacts");
    let mut paths = BTreeSet::new();
    let mut files = Vec::with_capacity(revision.files.len());
    for file in &revision.files {
        ensure!(
            valid_path(&file.path),
            "unsafe artifact path {:?}",
            file.path
        );
        ensure!(
            paths.insert(file.path.to_ascii_lowercase()),
            "duplicate artifact path {:?}",
            file.path
        );
        ensure!(
            file.sha256.len() == 64 && file.sha256.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid SHA-256 for {}",
            file.path
        );
        http_url(&file.url)?;
        files.push(InstalledFile {
            path: file.path.clone(),
            bytes: file.bytes,
            sha256: file.sha256.to_ascii_lowercase(),
        });
    }
    files.sort_by(|lhs, rhs| lhs.path.cmp(&rhs.path));
    Ok(Receipt {
        model: model.to_owned(),
        revision: revision.id.clone(),
        files,
    })
}

pub fn install(
    client: &Client,
    home: &Path,
    kind: EntryKind,
    model: &str,
    revision: &Revision,
) -> Result<PathBuf> {
    let expected = receipt(model, revision)?;
    let parent = home.join(kind.collection()).join(model);
    fs::create_dir_all(&parent)?;
    let dir = parent.join(&revision.id);
    if dir.try_exists()? {
        verify_existing(&dir, &expected)
            .with_context(|| format!("checking existing revision at {}", dir.display()))?;
        return Ok(dir.join("files"));
    }

    let stage = tempfile::Builder::new()
        .prefix(".incoming-")
        .tempdir_in(&parent)?;
    for file in &revision.files {
        let path = stage.path().join("files").join(&file.path);
        fs::create_dir_all(path.parent().context("invalid file path")?)?;
        let output = File::create_new(&path)?;
        let response = client
            .get(http_url(&file.url)?)
            .send()
            .with_context(|| format!("downloading {}", file.path))?;
        verify_copy(
            accepted(response)?,
            BufWriter::new(&output),
            file.bytes,
            &file.sha256,
        )
        .with_context(|| format!("checking {}", file.path))?;
        output.sync_all()?;
    }
    let receipt_file = File::create_new(stage.path().join("receipt.json"))?;
    serde_json::to_writer(&receipt_file, &expected)?;
    receipt_file.sync_all()?;
    drop(receipt_file);
    match fs::rename(stage.path(), &dir) {
        Ok(()) => {}
        Err(_) if dir.is_dir() => verify_existing(&dir, &expected)?,
        Err(err) => return Err(err.into()),
    }
    Ok(dir.join("files"))
}

pub fn list(home: &Path, kind: EntryKind) -> Result<()> {
    let root = home.join(kind.collection());
    println!(
        "{}\tREVISION\tFILES\tBYTES\tDIRECTORY",
        if kind == EntryKind::Dataset {
            "DATASET"
        } else {
            "MODEL"
        }
    );
    if !root.try_exists()? {
        return Ok(());
    }
    let mut rows = Vec::new();
    for model in fs::read_dir(root)? {
        let model = model?;
        if !model.file_type()?.is_dir() {
            continue;
        }
        for revision in fs::read_dir(model.path())? {
            let revision = revision?;
            if !revision.file_type()?.is_dir()
                || revision
                    .file_name()
                    .to_string_lossy()
                    .starts_with(".incoming-")
            {
                continue;
            }
            let dir = revision.path();
            let receipt = installed_receipt(&dir)?;
            let files = receipt.files.len();
            let mut bytes = 0;
            for file in &receipt.files {
                ensure!(valid_path(&file.path), "invalid path in local receipt");
                let path = dir.join("files").join(&file.path);
                if fs::metadata(&path)
                    .map(|m| m.is_file() && m.len() == file.bytes)
                    .unwrap_or(false)
                {
                    bytes += file.bytes;
                } else {
                    bail!("local revision is incomplete at {}", path.display());
                }
            }
            rows.push((
                receipt.model,
                receipt.revision,
                files,
                bytes,
                dir.join("files"),
            ));
        }
    }
    rows.sort();
    for (model, revision, count, bytes, dir) in rows {
        println!("{model}\t{revision}\t{count}\t{bytes}\t{}", dir.display());
    }
    Ok(())
}
