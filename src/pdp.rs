use clap::{Args, Subcommand};

use crate::error::{Error, WithError as _};
use pkp_pdp_api_client::{OperationsOptions, PDPClient, SchedulesOptions};

const USER_AGENT: &str = "pkpic-spotter-rust/1.0";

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
