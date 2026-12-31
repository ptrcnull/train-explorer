use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Departure {
    pub id: String,
    pub category: String,
    pub comm: String,
    pub number: String,
    pub name: Option<String>,
    pub date: String,
    pub headsign: String,
    pub planned: jiff::ZonedDateTime,
    pub actual: Option<String>,
    pub platform: Option<String>,
}
