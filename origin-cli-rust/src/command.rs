use std::path::PathBuf;

use crate::{
    Connection,
    contract::{DerivationInput, EntryKind},
    downloads,
    registry::Registry,
};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "origin",
    version,
    about = "Discover and download models and datasets from an Origin registry"
)]
struct Options {
    #[command(flatten)]
    connection: Connection,
    /// Local model and dataset library. Defaults to "Origin Library" in your home directory.
    #[arg(long, env = "ORIGIN_HOME", global = true)]
    home: Option<PathBuf>,
    /// Browse or download versioned datasets in the dataset library.
    #[arg(long, global = true)]
    datasets: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List models available on the registry.
    Ls {
        /// One-based page number.
        #[arg(long, default_value_t = 1)]
        page: u64,
        /// Maximum entries per page. The registry defaults to 50.
        #[arg(long)]
        limit: Option<u32>,
        /// Search published entries.
        #[arg(long, short)]
        query: Option<String>,
    },
    /// Show a model's documentation, revisions and artifact details.
    Show { model: String },
    /// Download and verify every file in a revision.
    Download {
        model: String,
        /// Revision ID. Defaults to the first revision listed by the registry.
        #[arg(long)]
        revision: Option<String>,
    },
    /// List installed revisions in the local library. Works offline.
    Ps,
    /// Copy installed revisions from the previous default library. Works offline.
    MigrateLibrary,
    /// Build the current official source and replace this CLI executable.
    Upgrade {
        /// Use Docker Desktop to build a Windows executable.
        #[cfg(windows)]
        #[arg(long)]
        docker: bool,
    },
}

pub fn run() -> Result<()> {
    let options = Options::parse();
    let kind = if options.datasets {
        EntryKind::Dataset
    } else {
        EntryKind::Model
    };
    match &options.command {
        Command::Ps => {
            let using_default = options.home.is_none();
            let home = downloads::library(options.home)?;
            downloads::list(&home, kind)?;
            if using_default {
                downloads::suggest_migration(&home, kind);
            }
            return Ok(());
        }
        Command::MigrateLibrary => return downloads::migrate_library(options.home),
        Command::Upgrade { .. } => {
            #[cfg(windows)]
            let use_docker = matches!(options.command, Command::Upgrade { docker: true })
                || std::env::var("ORIGIN_INSTALL_WITH_DOCKER").map_or(
                    option_env!("ORIGIN_CLI_BUILD_WITH_DOCKER").is_some(),
                    |value| value == "1",
                );
            #[cfg(not(windows))]
            let use_docker = false;
            return crate::upgrade::run(use_docker);
        }
        _ => {}
    }
    let registry = Registry::new(options.connection.public_url()?)?;
    match options.command {
        Command::Ps | Command::MigrateLibrary | Command::Upgrade { .. } => unreachable!(),
        Command::Ls { page, limit, query } => {
            let listing = registry.catalog(kind, page, limit, query.as_deref())?;
            println!(
                "{}\tPUBLISHER\tCATEGORY\tNAME",
                if options.datasets { "DATASET" } else { "MODEL" }
            );
            let pages = listing
                .total
                .div_ceil(u64::from(listing.limit.max(1)))
                .max(1);
            for model in listing.entries {
                println!(
                    "{}\t{}\t{}\t{}",
                    model.id, model.publisher, model.category, model.name
                );
            }
            eprintln!(
                "Page {} of {pages} · {} matches",
                listing.page, listing.total
            );
        }
        Command::Show { model } => {
            let model = registry.entry(kind, &model)?;
            println!(
                "{} ({})\n{}\n\n{}",
                model.name, model.id, model.publisher, model.description
            );
            println!(
                "\n{}\n\nCategory: {}\nLicense: {}",
                model.documentation, model.category, model.license
            );
            if let Some(source) = &model.source {
                println!("Source: {source}");
            }
            for revision in &model.revisions {
                println!("\nRevision {}", revision.id);
                for record in &revision.provenance {
                    println!(
                        "  {} from {} at {}",
                        record.method, record.provider, record.at
                    );
                    println!("    {}", record.location);
                    if let Some(reference) = &record.reference {
                        println!("    Ref: {reference}");
                    }
                }
                if let Some(derivation) = &revision.derivation {
                    println!("  Derivation inputs:");
                    for input in &derivation.inputs {
                        match input {
                            DerivationInput::Internal { model, revision } => {
                                println!("    {model}@{revision}")
                            }
                            DerivationInput::External { url, reference } => {
                                println!("    {url}  (ref: {reference})")
                            }
                        }
                    }
                    println!(
                        "  Change: {}\n  At: {}\n  Output: {}@{}",
                        derivation.change, derivation.at, model.id, revision.id
                    );
                }
                for dep in &revision.datasets {
                    println!(
                        "  {:?} dataset: {}@{}/{}  SHA-256 {}",
                        dep.role, dep.dataset, dep.revision, dep.path, dep.sha256
                    );
                }
                for file in &revision.files {
                    println!(
                        "  {}  {}  {}  {} bytes",
                        file.path, file.format, file.quantization, file.bytes
                    );
                    println!("    SHA-256 {}\n    {}", file.sha256, file.url);
                }
            }
            println!("\n{}\n{}", model.usage.runtime, model.usage.example);
        }
        Command::Download { model, revision } => {
            let home = downloads::library(options.home)?;
            let model = registry.entry(kind, &model)?;
            let revision = match revision {
                Some(id) => model
                    .revisions
                    .iter()
                    .find(|r| r.id == id)
                    .with_context(|| format!("unknown revision {id}"))?,
                None => model
                    .revisions
                    .first()
                    .context("registry returned no revisions")?,
            };
            let path = registry.install(&home, kind, &model.id, revision)?;
            println!("{}", path.display());
        }
    }
    Ok(())
}
