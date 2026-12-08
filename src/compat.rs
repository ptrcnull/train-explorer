use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize, Serializer};

use crate::{
    db::{Database, RouteItem, Vehicle},
    error::{Error, bail},
    macros::timed,
};

#[derive(Serialize, Deserialize)]
pub struct JStop {
    pub id: u32,
    pub passenger: bool,
    pub name: String,
    pub vehicle: String,
    pub arrival: String,
    pub departure: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub new_track: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct JTrain {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    pub origin: String,
    pub destination: String,
    pub category: String,
    pub stops: Vec<JStop>,
}

#[derive(Serialize, Deserialize)]
pub struct JResponse {
    #[serde(flatten, serialize_with = "ordered_map")]
    pub output: HashMap<String, JTrain>,
}

fn ordered_map<S, K: Ord + Serialize, V: Serialize>(
    value: &HashMap<K, V>,
    serializer: S,
) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let ordered: BTreeMap<_, _> = value.iter().collect();
    ordered.serialize(serializer)
}

fn get_train_stops(route: &[RouteItem], vehicles: &[Vehicle]) -> Vec<JStop> {
    let has_distances = route.iter().map(|r| r.distance).max().unwrap_or_default() > 0;

    route
        .iter()
        .map(|ri| {
            let lp = ri.lp;

            let vehicle = vehicles
                .iter()
                .find(|v| (v.start..=v.end).contains(&lp))
                .map(|v| v.class.as_str())
                .unwrap_or("unknown");

            JStop {
                id: ri.stop_id as u32,
                passenger: ri.passenger,
                name: ri.stop_name.clone(),
                vehicle: vehicle.to_owned(),
                arrival: ri.arrival.0.clone(),
                departure: ri.departure.0.clone(),
                distance: if has_distances {
                    Some(ri.distance)
                } else {
                    None
                },
                platform: ri.arrival.1.clone(),
                track: ri.arrival.2.clone(),
                new_platform: if ri.departure.1 == ri.arrival.1 {
                    None
                } else {
                    ri.departure.1.clone()
                },
                new_track: if ri.departure.2 == ri.arrival.2 {
                    None
                } else {
                    ri.departure.2.clone()
                },
            }
        })
        .collect::<Vec<_>>()
}

pub fn get_trains_for_date(db: &mut Database, date: &str) -> Result<JResponse, Error> {
    let mut output: HashMap<String, JTrain> = HashMap::new();

    let trains = timed!("get trains", db.get_trains(date))?;
    if trains.is_empty() {
        bail!(NotFound, "no trains found for date {date}");
    }

    let mut vehicles_per_train = timed!("get vehicles", {
        let vehicles = db.get_vehicles_by_date(date)?;
        let mut result: HashMap<String, Vec<_>> = HashMap::new();
        for vehicle in vehicles {
            result
                .entry(vehicle.train.clone())
                .or_default()
                .push(vehicle);
        }
        result
    });

    let all_route_ids = trains.iter().map(|t| t.route).collect::<HashSet<_>>();
    let all_routes = timed!("get routes", db.get_routes(all_route_ids)?);

    for train in trains {
        let Some(route) = all_routes.get(&train.route) else {
            bail!("route not found for train {} ({})", train.id, train.route);
        };
        let vehicles = vehicles_per_train.remove(&train.id).unwrap_or_default();

        let stops = get_train_stops(route, &vehicles);

        let mut passenger_stops = stops.iter().filter(|s| s.passenger);
        let origin = if let Some(stop) = passenger_stops.next() {
            &stop.name
        } else {
            "unknown"
        };
        let destination = if let Some(stop) = passenger_stops.next_back() {
            &stop.name
        } else {
            "unknown"
        };

        let id = if !train.number.trim().is_empty() {
            train.number
        } else {
            train.comm.clone()
        };

        let name = if !train.name.trim().is_empty() {
            Some(train.name)
        } else {
            None
        };

        let number = if !train.comm.trim().is_empty() {
            Some(train.comm)
        } else {
            None
        };

        let train = JTrain {
            id,
            name,
            number,
            origin: origin.to_owned(),
            destination: destination.to_owned(),
            category: train.category,
            stops,
        };

        output.insert(train.id.clone(), train);
    }

    let response = JResponse { output };

    Ok(response)
}
