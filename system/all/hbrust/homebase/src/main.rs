//! Everything for homebase.
#![feature(exit_status_error)]

mod develop;
mod hack;
mod paths;
mod search;
mod shcomp;
mod trace;

use clap::{Parser, Subcommand};
use logging_options::backend::Backend;

fn main() -> yaffa::Result<()> {
    use yaffa::App as _;

    HbApp.run_main()
}

#[derive(Copy, Clone, Debug, Default)]
struct HbApp;

impl yaffa::App for HbApp {
    type Options = Options;
}

impl yaffa::RunWith<Options> for HbApp {
    fn run_with(self, opts: Options) -> yaffa::Result<()> {
        use Command::*;

        log::debug!("initializing logging");
        env_logger::Logger::init_from_options(&opts.logging);
        log::debug!("initialized logging for {:#?}", opts);

        match opts.cmd {
            NixDevelop { flake, cmd } => develop::develop(&flake, &cmd),
            Hack(opts) => hack::run(opts),
            Search { regex } => search::search(&regex),
            Shcomp { shell } => shcomp::shcomp::<Options>(shell),
        }
    }
}

/// Everything for homebase.
#[derive(derive_more::Debug, Parser)]
#[command(name = "homebase", version)]
struct Options {
    /// The [logging_options::StandardConsole] options
    #[debug(skip)]
    #[command(flatten)]
    logging: logging_options::StandardConsole,

    #[command(subcommand)]
    cmd: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Wrap 'nix develop' shell w/ some homebase love
    NixDevelop {
        /// The flake installable whose dev shell to enter, e.g. `.#hbrust`
        #[arg(long, default_value = ".")]
        flake: String,

        /// A command (and its arguments) to run inside the shell; these are
        /// joined with spaces into one bash script, as `ssh` does
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        cmd: Vec<String>,
    },

    /// Generate new projects from templates
    Hack(hack::Options),

    /// Search the pinned nixpkgs for packages matching REGEX
    #[command(long_about = search_long_about())]
    Search {
        /// A case-insensitive regex matched against attribute paths and package names
        regex: regex::Regex,
    },

    /// Print a shell completion script, as in: eval "$(homebase shcomp)"
    Shcomp {
        /// The shell to generate completions for [default: detected from the parent process]
        shell: Option<clap_complete::Shell>,
    },
}

fn search_long_about() -> String {
    format!(
        "Search the nixpkgs revision this flake is pinned to for packages \
         whose attribute path or package name matches REGEX \
         (case-insensitive). The pinned nixpkgs is:\n{}",
        paths::NIXPKGS_REF,
    )
}
