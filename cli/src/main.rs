// SPDX-FileCopyrightText: 2026 Marcus Baw and Baw Medical Ltd
// SPDX-License-Identifier: AGPL-3.0-or-later

use anyhow::Result;
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
use std::path::{Path, PathBuf};

mod commands;
mod config;
mod utils;

use commands::acquisitions::AcquisitionCommands;
use commands::allergies::AllergyCommands;
use commands::conditions::ConditionCommands;
use commands::config::ConfigCommands;
use commands::demographics::DemographicsCommands;
use commands::document::DocumentCommands;
use commands::family_history::FamilyHistoryCommands;
use commands::journal::JournalCommands;
use commands::mcp::McpCommands;
use commands::medications::MedicationCommands;
use commands::observations::ObservationCommands;
use commands::remote::RemoteCommands;
use commands::state::StateCommands;
use commands::store::StoreCommands;
use commands::transport::TransportCommands;
use commands::user::UserCommands;
use commands::vaccinations::VaccinationCommands;

#[derive(Parser)]
#[command(name = "gitehr", version)]
#[command(about = "The Git-based Electronic Health Record", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    #[command(
        about = "Manage record-acquisition requests (SARs, portal pulls, paper)",
        arg_required_else_help = true
    )]
    Acquisitions {
        #[command(subcommand)]
        command: AcquisitionCommands,
    },
    #[command(
        about = "Manage typed allergy and adverse-reaction state",
        arg_required_else_help = true
    )]
    Allergies {
        #[command(subcommand)]
        command: AllergyCommands,
    },
    #[command(
        about = "Manage typed condition and problem-list state",
        arg_required_else_help = true
    )]
    Conditions {
        #[command(subcommand)]
        command: ConditionCommands,
    },
    #[command(
        about = "Generate shell completions",
        arg_required_else_help = true,
        long_about = r#"Generate shell completions for gitehr.

Examples:
  gitehr completions install
  gitehr completions zsh --dir ~/.zfunc
  gitehr completions bash > ~/.local/share/bash-completion/completions/gitehr

After `install`, follow its printed setup note, then restart your shell."#
    )]
    Completions {
        #[command(subcommand)]
        command: Option<commands::completions::CompletionCommand>,
        #[arg(help = "Shell type (bash, zsh, fish, powershell, elvish)")]
        shell: Option<clap_complete::Shell>,
        #[arg(long, short = 'd', help = "Output directory")]
        dir: Option<PathBuf>,
    },
    /// Manage local GitEHR configuration
    Config {
        #[command(subcommand)]
        command: ConfigCommands,
    },
    #[command(about = "Remove a stale legacy encryption marker")]
    Decrypt {
        #[arg(long, help = "Key source (currently ignored)")]
        key: Option<String>,
    },
    #[command(
        about = "Manage typed patient demographics state",
        arg_required_else_help = true
    )]
    Demographics {
        #[command(subcommand)]
        command: DemographicsCommands,
    },
    #[command(
        about = "Attach and verify source Documents",
        alias = "attach",
        arg_required_else_help = true
    )]
    Document {
        #[command(subcommand)]
        command: DocumentCommands,
    },
    #[command(about = "Report that encryption at rest is not implemented")]
    Encrypt {
        #[arg(long, help = "Key source (currently ignored)")]
        key: Option<String>,
    },
    #[command(
        name = "family-history",
        about = "Manage typed family-history state",
        arg_required_else_help = true
    )]
    FamilyHistory {
        #[command(subcommand)]
        command: FamilyHistoryCommands,
    },
    #[command(about = "Launch the GitEHR graphical interface")]
    Gui {
        #[arg(
            long,
            help = "Allow launching a bundled GUI binary from .gitehr/gitehr-gui"
        )]
        allow_bundled: bool,
    },
    #[command(
        about = "Import journal entries or documents from a file or directory",
        arg_required_else_help = true
    )]
    Import {
        #[arg(long, value_enum, help = "What kind of data to import")]
        mode: commands::import::ImportMode,
        #[arg(help = "File or directory to import")]
        path: std::path::PathBuf,
    },
    #[command(
        about = "Manage append-only journal entries",
        arg_required_else_help = true
    )]
    Journal {
        #[command(subcommand)]
        command: JournalCommands,
    },
    #[command(about = "Run the built-in MCP server", arg_required_else_help = true)]
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },
    #[command(about = "Manage typed medication state", arg_required_else_help = true)]
    Medications {
        #[command(subcommand)]
        command: MedicationCommands,
    },
    #[command(
        about = "Manage typed observation state (vitals, labs, and similar measurements)",
        arg_required_else_help = true
    )]
    Observations {
        #[command(subcommand)]
        command: ObservationCommands,
    },
    /// List installed plugins (gitehr-<command> executables on PATH)
    Plugins,
    #[command(about = "Manage named sync remotes")]
    Remote {
        #[command(subcommand)]
        command: Option<RemoteCommands>,
    },
    #[command(about = "Inspect and update mutable state files")]
    State {
        #[command(subcommand)]
        command: Option<StateCommands>,
    },
    #[command(about = "Summarise the current repository", visible_alias = "st")]
    Status,
    #[command(
        about = "Manage a multi-patient Store and Main Patient Index",
        arg_required_else_help = true
    )]
    Store {
        #[command(subcommand)]
        command: StoreCommands,
    },
    #[command(about = "Package or extract a portable repository archive")]
    Transport {
        #[command(subcommand)]
        command: Option<TransportCommands>,
    },
    #[command(about = "Upgrade the current repository to this CLI version")]
    Upgrade,
    #[command(
        name = "upgrade-binary",
        about = "Update the bundled binary to the current CLI version"
    )]
    UpgradeBinary,
    #[command(
        about = "Manage contributors and the active author",
        visible_alias = "contributor"
    )]
    User {
        #[command(subcommand)]
        command: Option<UserCommands>,
    },
    #[command(
        about = "Manage typed vaccination and immunisation state",
        visible_aliases = ["immunisations", "immunizations"],
        arg_required_else_help = true
    )]
    Vaccinations {
        #[command(subcommand)]
        command: VaccinationCommands,
    },
    #[command(about = "Check that the Git history keeps the journal append-only")]
    Verify,
    #[command(about = "Print the CLI and Git versions", visible_alias = "v")]
    Version,
    /// Run an installed `gitehr-<command>` plugin from PATH. Any subcommand
    /// that is not built in is dispatched here; built-ins always take priority.
    #[command(external_subcommand)]
    External(Vec<String>),
}

/// Restore the default SIGPIPE action on Unix, so that a closed output pipe
/// (for example `gitehr journal list | head -3`) ends the process silently
/// instead of making the next `println!` panic with "Broken pipe". Rust sets
/// SIGPIPE to ignored before `main` runs.
#[cfg(unix)]
fn reset_sigpipe() {
    // SAFETY: called once at the start of `main`, before any other thread
    // exists; setting a signal disposition to `SIG_DFL` has no other effect.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[cfg(not(unix))]
fn reset_sigpipe() {}

fn main() -> Result<()> {
    reset_sigpipe();

    let mut args = std::env::args().collect::<Vec<_>>();
    // Normalise only a lone version flag, never an argument to a subcommand.
    if args.len() == 2 && matches!(args[1].as_str(), "-v" | "-version") {
        args[1] = "--version".into();
    }
    let mut cmd = Cli::command();
    if args.len() == 1 {
        let version = cmd.get_version().unwrap_or_default();
        println!("GitEHR {}", version);
        println!();
        command_with_plugin_help().print_help()?;
        println!();
        return Ok(());
    }
    if args.len() == 2 && bare_command_help_target(&args[1]).is_some() {
        let help_args = [args[0].as_str(), args[1].as_str(), "--help"];
        match cmd.clone().try_get_matches_from(help_args) {
            Err(error) if error.kind() == clap::error::ErrorKind::DisplayHelp => {
                error.print()?;
                return Ok(());
            }
            _ => {}
        }
        cmd.print_help()?;
        println!();
        return Ok(());
    }

    let matches = match cmd.try_get_matches_from(&args) {
        Ok(matches) => matches,
        // Plugin discovery scans PATH. Only do it for help, not version
        // flags or commands that don't need a plugin listing.
        Err(error) if error.kind() == clap::error::ErrorKind::DisplayHelp => {
            command_with_plugin_help().get_matches_from(&args)
        }
        Err(error) => error.exit(),
    };
    let mut cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(e) => e.exit(),
    };

    // Resolve the Store/repo working context before dispatch (ADR-0005).
    apply_context(&mut cli.command)?;

    match cli.command {
        Commands::Acquisitions { command } => commands::acquisitions::run(command)?,
        Commands::Allergies { command } => commands::allergies::run(command)?,
        Commands::Conditions { command } => commands::conditions::run(command)?,
        Commands::Completions {
            command,
            shell,
            dir,
        } => {
            let mut cmd = Cli::command();
            commands::completions::run(command, shell, dir.as_deref(), &mut cmd)?;
        }
        Commands::Config { command } => commands::config::run(command)?,
        Commands::Decrypt { key } => commands::decrypt::run(key.as_deref())?,
        Commands::Demographics { command } => commands::demographics::run(command)?,
        Commands::Document { command } => commands::document::run(command)?,
        Commands::Encrypt { key } => commands::encrypt::run(key.as_deref())?,
        Commands::FamilyHistory { command } => commands::family_history::run(command)?,
        Commands::Gui { allow_bundled } => commands::gui::run(allow_bundled)?,
        Commands::Import { mode, path } => commands::import::run(mode, &path)?,
        Commands::Journal { command } => commands::journal::run(command)?,
        Commands::Mcp { command } => commands::mcp::run(command)?,
        Commands::Medications { command } => commands::medications::run(command)?,
        Commands::Observations { command } => commands::observations::run(command)?,
        Commands::Plugins => {
            commands::plugin::list(&commands::plugin::builtin_names(&Cli::command()))?
        }
        Commands::Remote { command } => commands::remote::run(command)?,
        Commands::State { command } => commands::state::run(command)?,
        Commands::Status => commands::status::run()?,
        Commands::Store { command } => commands::store::run(command)?,
        Commands::Transport { command } => commands::transport::run(command)?,
        Commands::Upgrade => commands::upgrade::run()?,
        Commands::UpgradeBinary => commands::upgrade_binary::run()?,
        Commands::User { command } => commands::user::run(command)?,
        Commands::Vaccinations { command } => commands::vaccinations::run(command)?,
        Commands::Verify => commands::verify::run()?,
        Commands::Version => commands::version::run(),
        Commands::External(args) => commands::plugin::run(args)?,
    }

    Ok(())
}

fn command_with_plugin_help() -> clap::Command {
    let cmd = Cli::command();
    let builtins = commands::plugin::builtin_names(&cmd);
    match commands::plugin::plugins_help_section(&builtins) {
        Some(section) => cmd.after_help(section),
        None => cmd,
    }
}

fn bare_command_help_target(command: &str) -> Option<&'static str> {
    match command {
        "acquisitions" => Some("acquisitions"),
        "allergies" => Some("allergies"),
        "attach" | "document" => Some("document"),
        "completions" => Some("completions"),
        "conditions" => Some("conditions"),
        "config" => Some("config"),
        "demographics" => Some("demographics"),
        "family-history" => Some("family-history"),
        "import" => Some("import"),
        "journal" => Some("journal"),
        "mcp" => Some("mcp"),
        "medications" => Some("medications"),
        "observations" => Some("observations"),
        "store" => Some("store"),
        "immunisations" | "immunizations" | "vaccinations" => Some("vaccinations"),
        _ => None,
    }
}

/// Make external (user-cwd-relative) path arguments absolute before context
/// resolution changes the working directory. Repo-relative paths (journal
/// drafts, Document paths to verify) are intentionally left alone.
fn absolutize_external_paths(command: &mut Commands, base: &Path) {
    fn fix_pb(p: &mut PathBuf, base: &Path) {
        if p.is_relative() {
            *p = base.join(&*p);
        }
    }
    fn fix_str(s: &mut String, base: &Path) {
        if Path::new(s.as_str()).is_relative() {
            *s = base.join(&*s).to_string_lossy().into_owned();
        }
    }
    match command {
        Commands::Import { path, .. } => fix_pb(path, base),
        Commands::Journal {
            command: JournalCommands::Add { file: Some(f), .. },
        } if f != "-" => fix_str(f, base),
        Commands::State {
            command: Some(StateCommands::Set { file: Some(f), .. }),
        } if f != "-" => fix_str(f, base),
        Commands::Document {
            command: DocumentCommands::Add { paths, .. },
        } => {
            for path in paths {
                fix_pb(path, base);
            }
        }
        Commands::Vaccinations {
            command:
                VaccinationCommands::Add {
                    fhir_json: Some(path),
                    ..
                },
        } => fix_pb(path, base),
        Commands::FamilyHistory {
            command:
                FamilyHistoryCommands::Add {
                    fhir_json: Some(path),
                    ..
                },
        } => fix_pb(path, base),
        Commands::Transport {
            command: Some(transport),
        } => match transport {
            TransportCommands::Create { output, .. } => {
                if let Some(o) = output {
                    fix_str(o, base);
                }
            }
            TransportCommands::Extract { archive, output } => {
                fix_str(archive, base);
                if let Some(o) = output {
                    fix_str(o, base);
                }
            }
        },
        _ => {}
    }
}

/// Resolve the Store/repo working context for the command and change into it
/// (ADR-0005). Repo-level commands resolve a subject repo (with single-subject
/// auto-target); store commands resolve the Store root. Global commands - and
/// `store init`, which creates a Store - return without ever reading the cwd,
/// which may be invalid (e.g. a deleted directory inherited from a parent).
fn apply_context(command: &mut Commands) -> Result<()> {
    enum Ctx {
        None,
        Store,
        Repo,
    }
    let ctx = match command {
        Commands::Store {
            command: StoreCommands::Init { .. },
        } => Ctx::None,
        Commands::Config { .. } => Ctx::None,
        Commands::Store { .. } => Ctx::Store,
        Commands::Journal { .. }
        | Commands::State { .. }
        | Commands::Demographics { .. }
        | Commands::Acquisitions { .. }
        | Commands::Allergies { .. }
        | Commands::Conditions { .. }
        | Commands::FamilyHistory { .. }
        | Commands::Medications { .. }
        | Commands::Observations { .. }
        | Commands::Vaccinations { .. }
        | Commands::Remote { .. }
        | Commands::Encrypt { .. }
        | Commands::Decrypt { .. }
        | Commands::Status
        | Commands::Verify
        | Commands::Transport { .. }
        | Commands::Document { .. }
        | Commands::Import { .. }
        | Commands::User { .. } => Ctx::Repo,
        _ => Ctx::None,
    };
    let target = match ctx {
        Ctx::None => return Ok(()),
        Ctx::Store => commands::context::resolve_store_root()?,
        Ctx::Repo => {
            // External path args are made absolute against the cwd before the cd.
            let cwd = std::env::current_dir()?;
            absolutize_external_paths(command, &cwd);
            commands::context::resolve_repo_root()?
        }
    };
    std::env::set_current_dir(target)?;
    Ok(())
}
