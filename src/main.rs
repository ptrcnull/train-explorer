use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod compat;
mod db;
mod debug;
mod download;
mod error;
mod import;
mod kpd;
mod macros;
mod pdp;
mod plk;
mod server;

use crate::{
    db::Database,
    error::{Error, WithError as _, bail},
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

        #[arg(long)]
        /// Suppress log messages.
        quiet: bool,
    },
    Import {
        #[arg(help = "Target file to import (.csv.xz or .json)", required = true)]
        target: PathBuf,

        #[arg(long)]
        /// Single date to import
        date: Option<String>,
    },
    UpdatePlkStops,
    UpdatePdpStops {
        /// Token to access PDP API
        #[arg(long, env = "PDP_TOKEN")]
        token: String,
    },
    Serve {
        #[arg(
            long,
            help = "Bind address for the HTTP server",
            default_value = "127.0.0.1:3333"
        )]
        bind: String,
    },
    /// Perform random debug actions.
    Debug {
        #[command(subcommand)]
        cmd: debug::DebugCommand,
    },
}

fn main() -> Result<(), Error> {
    let env = env_logger::Env::default().filter_or("RUST_LOG", "info");
    env_logger::builder().parse_env(env).init();

    let args = MyArgs::parse();

    match args.cmd {
        Command::Download {
            output,
            password,
            quiet,
        } => {
            if quiet {
                download::download(&output, &password, true)?
            } else {
                timed!(
                    "download csv",
                    download::download(&output, &password, false)?
                );
            }

            Ok(())
        }
        Command::Import { target, date: _ } => {
            let mut db = Database::connect()?;

            let Some(ext) = target.extension() else {
                return import::from_csv_dir(target, db);
            };

            if ext == "xz" {
                import::from_csv_xz(target, &mut db)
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
        Command::UpdatePdpStops { token } => pdp::update_pdp_stops(token),

        Command::Serve { bind } => run_server(&bind),

        Command::Debug { cmd } => cmd.run(),
    }
}

pub fn update_plk_stops() -> Result<(), Error> {
    let mut db = Database::connect()?;
    let mut existing = db.get_stops()?;

    let new_points = plk::get_map_points()?;

    let mut update = vec![];

    for stop in new_points.into_values() {
        let id = stop.object_id as i32;
        let name = Some(stop.name);

        if let Some(mut existing) = existing.remove(&id)
            && existing.plk_name != name
        {
            existing.plk_name = name;
            update.push(existing);
        }
    }

    if !update.is_empty() {
        timed!("update stops", {
            db.save_stops(update)
                .with_err_msg("could not update stops with PLK names")?;
        });
    }

    Ok(())
}
