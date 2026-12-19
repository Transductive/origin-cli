use std::{
    collections::{BTreeMap, BTreeSet},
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
    path.or_else(|| dirs::home_dir().map(|dir| dir.join("Origin Library")))
        .context("could not locate your home directory; set ORIGIN_HOME or use --home")
}

fn previous_library() -> Option<PathBuf> {
    dirs::data_local_dir().map(|dir| dir.join("Origin"))
}

pub(crate) fn suggest_migration(home: &Path, kind: EntryKind) {
    let collection = kind.collection();
    if !home.join(collection).is_dir()
        && let Some(previous) = previous_library()
        && previous.join(collection).is_dir()
    {
        eprintln!(
            "Previous library found at {}. Use `origin migrate-library` to copy it to {}.",
            previous.display(),
            home.display()
        );
    }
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
    install_with_observer(client, home, kind, model, revision, |_| {})
}

pub(crate) fn install_with_observer(
    client: &Client,
    home: &Path,
    kind: EntryKind,
    model: &str,
    revision: &Revision,
    mut on_attempt: impl FnMut(&str),
) -> Result<PathBuf> {
    let expected = receipt(model, revision)?;
    let urls: BTreeMap<_, _> = revision
        .files
        .iter()
        .map(|file| (file.path.as_str(), &file.url))
        .collect();
    install_verified(home, kind, &expected, |artifact| {
        on_attempt(&artifact.path);
        let response = client.get(http_url(urls[artifact.path.as_str()])?).send()?;
        accepted(response)
    })
}

fn install_verified<R: Read>(
    home: &Path,
    kind: EntryKind,
    expected: &Receipt,
    mut open: impl FnMut(&InstalledFile) -> Result<R>,
) -> Result<PathBuf> {
    let parent = home.join(kind.collection()).join(&expected.model);
    let dir = parent.join(&expected.revision);
    if dir.try_exists()? {
        verify_existing(&dir, expected)
            .with_context(|| format!("checking existing revision at {}", dir.display()))?;
        return Ok(dir.join("files"));
    }

    fs::create_dir_all(&parent)?;
    let stage = tempfile::Builder::new()
        .prefix(".incoming-")
        .tempdir_in(&parent)?;
    for file in &expected.files {
        let path = stage.path().join("files").join(&file.path);
        fs::create_dir_all(path.parent().context("invalid file path")?)?;
        let output = File::create_new(&path)?;
        verify_copy(
            open(file).with_context(|| format!("opening {}", file.path))?,
            BufWriter::new(&output),
            file.bytes,
            &file.sha256,
        )
        .with_context(|| format!("checking {}", file.path))?;
        output.sync_all()?;
    }
    let receipt_file = File::create_new(stage.path().join("receipt.json"))?;
    serde_json::to_writer(&receipt_file, expected)?;
    receipt_file.sync_all()?;
    drop(receipt_file);
    match fs::rename(stage.path(), &dir) {
        Ok(()) => {}
        Err(_) if dir.is_dir() => verify_existing(&dir, expected)?,
        Err(err) => return Err(err.into()),
    }
    Ok(dir.join("files"))
}

fn revision_directories(home: &Path, kind: EntryKind) -> Result<Vec<PathBuf>> {
    let root = home.join(kind.collection());
    let mut revisions = Vec::new();
    if !root.try_exists()? {
        return Ok(revisions);
    }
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
            revisions.push(revision.path());
        }
    }
    revisions.sort();
    Ok(revisions)
}

pub fn list(home: &Path, kind: EntryKind) -> Result<()> {
    println!(
        "{}\tREVISION\tFILES\tBYTES\tDIRECTORY",
        kind.as_str().to_ascii_uppercase()
    );
    let mut rows = Vec::new();
    for dir in revision_directories(home, kind)? {
        let receipt = installed_receipt(&dir)?;
        let files = receipt.files.len();
        let mut bytes = 0;
        for file in &receipt.files {
            ensure!(valid_path(&file.path), "invalid path in local receipt");
            let path = dir.join("files").join(&file.path);
            if fs::metadata(&path).is_ok_and(|m| m.is_file() && m.len() == file.bytes) {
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
    rows.sort();
    for (model, revision, count, bytes, dir) in rows {
        println!("{model}\t{revision}\t{count}\t{bytes}\t{}", dir.display());
    }
    Ok(())
}

pub(crate) fn migrate_library(path: Option<PathBuf>) -> Result<()> {
    let previous = previous_library().context("could not locate the previous Origin library")?;
    let home = library(path)?;
    if !previous.try_exists()? {
        println!("No previous library at {}.", previous.display());
        return Ok(());
    }
    let count = copy_library(&previous, &home)?;
    println!("{count} verified revision(s) at {}.", home.display());
    Ok(())
}

fn copy_library(previous: &Path, home: &Path) -> Result<usize> {
    if home.try_exists()? {
        ensure!(
            previous.canonicalize()? != home.canonicalize()?,
            "choose a different destination from the previous library"
        );
    }
    let mut count = 0;
    for kind in [EntryKind::Model, EntryKind::Dataset] {
        for dir in revision_directories(previous, kind)? {
            let expected = installed_receipt(&dir)?;
            ensure!(
                valid_id(&expected.model)
                    && valid_id(&expected.revision)
                    && dir.ends_with(Path::new(&expected.model).join(&expected.revision))
                    && !expected.files.is_empty()
                    && expected.files.iter().all(|file| valid_path(&file.path)),
                "invalid receipt at {}",
                dir.display()
            );
            install_verified(home, kind, &expected, |artifact| {
                Ok(File::open(dir.join("files").join(&artifact.path))?)
            })
            .with_context(|| format!("copying {}", dir.display()))?;
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_revision(
        root: &Path,
        kind: EntryKind,
        revision: &str,
        data: &[u8],
    ) -> Result<PathBuf> {
        let dir = root.join(kind.collection()).join("example").join(revision);
        fs::create_dir_all(dir.join("files"))?;
        fs::write(dir.join("files").join("artifact.bin"), data)?;
        let receipt = Receipt {
            model: "example".into(),
            revision: revision.into(),
            files: vec![InstalledFile {
                path: "artifact.bin".into(),
                bytes: data.len().try_into()?,
                sha256: hex::encode(Sha256::digest(data)),
            }],
        };
        serde_json::to_writer(File::create(dir.join("receipt.json"))?, &receipt)?;
        Ok(dir)
    }

    #[test]
    fn legacy_copy_retains_sources_and_is_retryable_without_publishing_corrupt_data() -> Result<()>
    {
        let temp = tempfile::tempdir()?;
        let previous = temp.path().join("previous");
        let home = temp.path().join("new");
        let model = write_revision(&previous, EntryKind::Model, "v1", b"model")?;
        let dataset = write_revision(&previous, EntryKind::Dataset, "v1", b"data")?;
        assert_eq!(copy_library(&previous, &home)?, 2);
        assert_eq!(copy_library(&previous, &home)?, 2);
        for source in [model, dataset] {
            let dest = home.join(source.strip_prefix(&previous)?);
            assert_eq!(
                fs::read(source.join("receipt.json"))?,
                fs::read(dest.join("receipt.json"))?
            );
            assert_eq!(
                fs::read(source.join("files/artifact.bin"))?,
                fs::read(dest.join("files/artifact.bin"))?
            );
        }

        let broken = write_revision(&previous, EntryKind::Model, "v2", b"good")?;
        fs::write(broken.join("files/artifact.bin"), b"bad!")?;
        let error = copy_library(&previous, &home).unwrap_err();
        assert!(format!("{error:#}").contains("SHA-256 mismatch"));
        assert!(!home.join(broken.strip_prefix(&previous)?).exists());
        Ok(())
    }
}
