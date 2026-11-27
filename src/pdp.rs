use clap::{Args, Subcommand};

use crate::{
    db::{Database, Stop},
    error::{Error, WithError as _},
    macros::timed,
};
use pkp_pdp_api_client::{OperationsOptions, PDPClient, SchedulesOptions, StationsOptions};

const USER_AGENT: &str = "pkpic-spotter-rust/1.0";

pub fn update_pdp_stops(token: String) -> Result<(), Error> {
    let mut db = Database::connect()?;
    let mut existing = db.get_stops()?;

    let client = PDPClient::new(token, USER_AGENT.to_owned());
    let mut opts = StationsOptions::default();
    opts.page_size = Some(5000);

    let mut new_stations = vec![];

    loop {
        let res = client
            .stations(&opts)
            .with_err_msg("could not get stations from PDP API")?;
        new_stations.extend(res.stations);
        if new_stations.len() == res.total_count {
            break;
        }
        opts.page = Some(res.page + 1);
    }

    let mut update = vec![];

    let total = existing.len();

    for station in new_stations {
        let Some(mut stop) = existing.remove(&station.id) else {
            let stop = Stop {
                id: station.id,
                epa: None,
                hafas: None,
                kpd_name: station.name,
                plk_name: None,
            };
            update.push(stop);
            continue;
        };

        if stop.kpd_name != station.name {
            stop.kpd_name = station.name;
            update.push(stop);
        }
    }

    eprintln!("stops: updated {} / total {total}", update.len());

    if !update.is_empty() {
        timed!("update stops", {
            db.save_stops(update)
                .with_err_msg("could not update stops with PDP names")?;
        });
    }

    Ok(())
}

#[derive(Args)]
pub struct PdpCommand {
    /// Token to access PDP API
    #[arg(long, env = "PDP_TOKEN")]
    token: String,

    #[command(subcommand)]
    cmd: PdpSubcommand,
}

#[derive(Subcommand)]
enum PdpSubcommand {
    GetPdpSchedules,
    GetPdpOperations,
}

impl PdpCommand {
    pub fn run(self) -> Result<(), Error> {
        let client = PDPClient::new(self.token, USER_AGENT.to_owned());

        match self.cmd {
            PdpSubcommand::GetPdpSchedules => {
                let mut opts = SchedulesOptions::default();
                opts.carriers_include = vec!["IC".to_owned()];
                dbg!(client.schedules(&opts))
                    .map(|_res| ())
                    .with_err_msg("could not get schedules")
            }
            PdpSubcommand::GetPdpOperations => {
                let mut opts = OperationsOptions::default();
                opts.carriers_include = vec!["IC".to_owned()];
                dbg!(client.operations(&opts))
                    .map(|_res| ())
                    .with_err_msg("could not get operations")
            }
        }
    }
}
