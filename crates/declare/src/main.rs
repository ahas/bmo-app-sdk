//! `bmo-app-declare`: reads an application's `bmo-app.toml` and writes the repository's
//! generated declarations beside it, or says which of them the manifest no longer stands for;
//! and asks the account service what a deployment step needs of it.

use std::path::PathBuf;
use std::process::ExitCode;

use bmo_app_declare::{answer_readings, answer_relations, answer_slot};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "bmo-app-declare",
    about = "Generate an application's declarations from its bmo-app.toml manifest",
    args_conflicts_with_subcommands = true,
    subcommand_negates_reqs = true
)]
struct Cli {
    /// Say which generated files the manifest no longer stands for, writing nothing.
    #[arg(long)]
    check: bool,
    /// The manifest to read.
    #[arg(required = true)]
    manifest: Option<PathBuf>,
    #[command(subcommand)]
    verb: Option<Verb>,
}

#[derive(Subcommand)]
enum Verb {
    /// Declare a repository's relations under its key.
    Relations {
        /// The namespace of the key.
        namespace: String,
        /// The file of `[[relation]]` tables.
        #[arg(long, default_value = "relations.toml")]
        file: PathBuf,
    },
    /// Print the address of the service that fills a slot; end with 3 where none does.
    Slot {
        slot: String,
        /// The namespace of the key the list is asked under.
        #[arg(long)]
        namespace: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match (cli.verb, cli.manifest) {
        (Some(Verb::Relations { namespace, file }), _) => answer_relations(&namespace, &file),
        (Some(Verb::Slot { slot, namespace }), _) => answer_slot(&namespace, &slot),
        (None, Some(manifest)) => answer_readings("bmo-app-declare", &manifest, cli.check),
        (None, None) => ExitCode::from(2),
    }
}
