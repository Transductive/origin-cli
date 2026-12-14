use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};
use semver::Version;

const SOURCE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), ".git");
const BRANCH: &str = "main";
const PROJECT: &str = "origin-cli-rust";

pub(crate) fn run(use_docker: bool) -> Result<()> {
    let current = env::current_exe().context("could not find the running Origin executable")?;
    let bin = current
        .parent()
        .context("could not find the Origin bin directory")?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(bin.join(".origin-upgrade.lock"))
        .with_context(|| format!("could not open the upgrade lock in {}", bin.display()))?;
    lock.try_lock()
        .context("could not acquire the upgrade lock; another upgrade may be running")?;

    let stage = tempfile::Builder::new()
        .prefix("origin-upgrade-")
        .tempdir()?;
    let checkout = stage.path().join("source");
    println!("Building Origin from {SOURCE} ({BRANCH}).");
    run_step(
        Command::new("git")
            .args([
                "clone",
                "--depth",
                "1",
                "--filter=blob:none",
                "--sparse",
                "--branch",
                BRANCH,
                "--",
                SOURCE,
            ])
            .arg(&checkout),
        "fetch the official CLI source",
    )?;
    run_step(
        Command::new("git")
            .current_dir(&checkout)
            .args(["sparse-checkout", "set", PROJECT]),
        "check out the CLI project",
    )?;
    run_step(
        Command::new("git")
            .current_dir(&checkout)
            .args(["rev-parse", "--short", "HEAD"]),
        "identify the source revision",
    )?;

    let replacement = build(&checkout, &stage.path().join("install"), use_docker)?;
    let target = replacement_version(&replacement)?;
    let installed = Version::parse(env!("CARGO_PKG_VERSION"))?;
    ensure!(
        target >= installed,
        "official source builds Origin {target}, which is older than the installed {installed}"
    );
    self_replace::self_replace(replacement)
        .with_context(|| format!("could not replace {}", current.display()))?;
    println!("Installed Origin {target} at {}.", current.display());
    Ok(())
}

fn replacement_version(path: &Path) -> Result<Version> {
    let output = Command::new(path)
        .arg("--version")
        .output()
        .context("could not run the staged Origin executable")?;
    ensure!(
        output.status.success(),
        "staged Origin version check failed ({})",
        output.status
    );
    let version = std::str::from_utf8(&output.stdout)?
        .trim()
        .strip_prefix("origin ")
        .context("staged executable did not report an Origin version")?;
    Version::parse(version).context("staged executable reported an invalid Origin version")
}

fn build(checkout: &Path, install: &Path, use_docker: bool) -> Result<PathBuf> {
    let project = checkout.join(PROJECT);
    let executable = format!("origin{}", env::consts::EXE_SUFFIX);
    if use_docker {
        run_step(
            Command::new("docker")
                .current_dir(checkout)
                .args(["build", "--target", "public-windows-artifact", "-f"])
                .arg(project.join("Dockerfile"))
                .args([
                    "--output",
                    &format!("type=local,dest={}", install.display()),
                    ".",
                ]),
            "build Origin with Docker",
        )?;
        return Ok(install.join(executable));
    }

    run_step(
        Command::new("cargo")
            .current_dir(project)
            .args([
                "install", "--locked", "--path", ".", "--bin", "origin", "--root",
            ])
            .arg(install),
        "build Origin with Cargo",
    )?;
    Ok(install.join("bin").join(executable))
}

fn run_step(command: &mut Command, description: &str) -> Result<()> {
    let status = command.status().with_context(|| {
        format!(
            "could not {description}; check that {:?} is on PATH",
            command.get_program()
        )
    })?;
    ensure!(status.success(), "could not {description} ({status})");
    Ok(())
}
