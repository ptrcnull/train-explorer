use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod compat;
mod db;
mod download;
mod error;
mod import;
mod kpd;
mod macros;
mod plk;
mod server;

use crate::{
    db::Database,
    error::{Error, bail},
    macros::timed,
    server::run_server,
};

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[derive(Parser)]
struct MyArgs {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand)]
enum Command {
    Download {
        #[arg(long, help = "Directory to store data files.", required = true)]
        output: PathBuf,

        #[arg(long, help = "FTP password for KPD files.", required = true)]
        password: String,
    },
    Import {
        #[arg(help = "Target file to import (.csv.xz or .json)", required = true)]
        target: PathBuf,
    },
    UpdatePlkStops,
    Serve {
        #[arg(
            long,
            help = "Bind address for the HTTP server",
            default_value = "127.0.0.1:3333"
        )]
        bind: String,
    },
}

fn main() -> Result<(), Error> {
    let env = env_logger::Env::default().filter_or("RUST_LOG", "info");
    env_logger::builder().parse_env(env).init();

    let args = MyArgs::parse();

    match args.cmd {
        Command::Download { output, password } => {
            timed!("download csv", download::download(&output, &password)?);
            Ok(())
        }
        Command::Import { target } => {
            let db = Database::connect()?;

            let Some(ext) = target.extension() else {
                bail!("path does not have an extension: {}", target.display());
            };

            if ext == "xz" {
                import::from_csv_xz(target, db)
            } else if ext == "json" {
                import::from_json(target, db)
            } else {
                bail!("invalid extension: {ext:?}")
            }
        }
        Command::UpdatePlkStops => {
            let mut db = Database::connect()?;

            let stops = plk::get_map_points()?;

            db.insert_plk_stops(stops)
        }
        Command::Serve { bind } => {
            run_server(&bind)
        }
    }
}
