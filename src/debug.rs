use std::path::PathBuf;

use clap::Subcommand;

use crate::{
    db::Database,
    error::{Error, WithError as _},
    pdp::PdpCommand,
};

#[derive(Subcommand)]
pub enum DebugCommand {
    /// Get the list of all known dates.
    GetDates,

    /// Get legacy format JSON for a given date.
    GetTrainsJson {
        #[arg(help = "Date to query from the database", required = true)]
        date: String,

        #[arg(long, help = "File to save the JSON data into")]
        output: Option<PathBuf>,
    },

    /// Commands regarding the PDP API.
    Pdp(PdpCommand),
}

fn to_json<T>(data: &T, output: Option<PathBuf>) -> Result<(), Error>
where
    T: ?Sized + serde::Serialize,
{
    if let Some(output) = output {
        let mut file = std::fs::File::create(output).with_err_msg("could not open output file")?;
        serde_json::to_writer(&mut file, data).with_err_msg("could not serialize")?;
    } else {
        let json = serde_json::to_string(data).with_err_msg("could not serialize")?;
        println!("{json}");
    }

    Ok(())
}

impl DebugCommand {
    pub fn run(self) -> Result<(), Error> {
        match self {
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
                let trains = crate::compat::get_trains_for_date(&mut db, &date)?;

                to_json(&trains, output)?;

                Ok(())
            }
            DebugCommand::Pdp(cmd) => cmd.run(),
        }
    }
}
