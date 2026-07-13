use serde::Deserialize;

use crate::error::{Error, error};

#[derive(Debug, Deserialize)]
pub struct MapObject {
    #[serde(rename(deserialize = "objectId"))]
    pub object_id: u32,
    pub name: String,
}

#[derive(Debug, Deserialize)]
struct Response {
    #[serde(rename(deserialize = "MapObjects"))]
    pub map_objects: Vec<MapObject>,
}

pub fn get_stations() -> Result<Vec<MapObject>, Error> {
    let client = reqwest::blocking::Client::new();
    let res = client
        .get("https://skrj.plk-sa.pl/kalkulacja/js/PLKMapData_2024_2025.js.php")
        .send()
        .map_err(|err| error!("http error: {err}"))?
        .error_for_status()
        .map_err(|err| error!("unexpected status: {err}"))?;

    let body: String = res
        .text()
        .map_err(|err| error!("could not parse response: {err}"))?;

    let response: Response = serde_json::from_str(&body[14..].trim_end_matches(";"))
        .map_err(|err| error!("could not parse response: {err}"))?;

    Ok(response.map_objects)
}
