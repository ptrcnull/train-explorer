use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod compat;
mod db;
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
    pdp::PdpCommand,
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
        cmd: DebugCommand,
    },
}

#[derive(Subcommand)]
enum DebugCommand {
    /// Get the list of all known dates.
    GetDates,
    /// Get legacy format JSON for a given date.
    GetTrainsJson {
        #[arg(help = "Date to query from the database", required = true)]
        date: String,

        #[arg(long, help = "File to save the JSON data into")]
        output: Option<PathBuf>,
    },

    Pdp(PdpCommand),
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

        Command::Debug { cmd } => match cmd {
            DebugCommand::GetDates => {
                let mut db = Database::connect()?;
                let mut dates = db.get_all_dates()?;
                dates.sort();
                let dates = dates.join("\n");
                println!("{dates}");
                Ok(())
            }
            DebugCommand::GetTrainsJson { date, output } => {
                let mut db = Database::connect()?;
                let trains = server::get_trains_for_date(&mut db, &date)?;

                if let Some(output) = output {
                    let mut file =
                        std::fs::File::create(output).with_err_msg("could not open output file")?;
                    serde_json::to_writer(&mut file, &trains)
                        .with_err_msg("could not serialize")?;
                } else {
                    let json =
                        serde_json::to_string(&trains).with_err_msg("could not serialize")?;
                    println!("{json}");
                }

                Ok(())
            }
            DebugCommand::Pdp(cmd) => cmd.run(),
        },
    }
}
