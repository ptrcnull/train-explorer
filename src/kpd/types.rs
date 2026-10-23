use std::{
    collections::HashMap,
    hash::{DefaultHasher, Hash as _, Hasher as _},
};

use serde::Serialize;

use crate::{
    compat::JResponse,
    error::{Error, error},
};

use super::keys::*;

#[derive(Debug)]
pub struct Timetables {
    pub dates: HashMap<String, Timetable>,
    pub routes: HashMap<i32, Route>,
    pub stops: HashMap<i32, Stop>,
}

#[derive(Debug)]
pub struct Stop {
    pub epa: Option<i32>,
    pub hafas: Option<i32>,
    pub name: String,
}

#[derive(Debug, Serialize, Hash, PartialEq, Eq)]
pub struct Route(pub Vec<TrainStop>);

impl Route {
    pub fn get_hash(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }
}

impl Timetables {
    pub fn new() -> Self {
        Self {
            dates: HashMap::new(),
            routes: HashMap::new(),
            stops: HashMap::new(),
        }
    }

    pub fn from_legacy(date: &str, res: JResponse) -> Result<Self, Error> {
        let mut tts = Self::new();

        let mut timetable = Timetable::new();

        for train in res.output.into_values() {
            let mut vehicles: Vec<Vehicle> = vec![];

            for (ord, stop) in train.stops.iter().enumerate() {
                let id = stop.id as i32;
                tts.stops.entry(id).or_insert_with(|| Stop {
                    epa: None,
                    hafas: None,
                    name: stop.name.clone(),
                });

                if let Some(last_vehicle) = vehicles.last_mut()
                    && last_vehicle.class == stop.vehicle
                {
                    last_vehicle.to = ord
                } else {
                    vehicles.push(Vehicle::new(stop.vehicle.to_string(), ord));
                }
            }

            let mt = Train {
                id: train.id.clone(),
                comm: train.number.unwrap_or_default(),
                name: train.name.unwrap_or_default(),
                category: train.category,
                vehicles,
                stops: train
                    .stops
                    .into_iter()
                    .map(|js| TrainStop {
                        id: js.id as i32,
                        distance: js.distance.unwrap_or_default(),
                        passenger: js.passenger,
                        arrival: Event {
                            time: js.arrival,
                            platform: js.platform.clone(),
                            track: js.track.clone(),
                        },
                        departure: Event {
                            time: js.departure,
                            platform: js.new_platform.or(js.platform),
                            track: js.new_track.or(js.track),
                        },
                    })
                    .collect(),
                route: None,
            };
            timetable.trains.insert(train.id, mt);
        }

        tts.dates.insert(date.to_owned(), timetable);
        tts.optimize();

        Ok(tts)
    }

    pub fn add_record(&mut self, record: &csv::StringRecord) -> Result<(), Error> {
        let date = record.get(KEY_DEPARTURE_DATE).unwrap();
        if !self.dates.contains_key(date) {
            self.dates.insert(date.to_string(), Timetable::new());
        }

        let stop_id: i32 = record.get(KEY_STATION_ID).unwrap().parse().unwrap();

        self.stops.entry(stop_id).or_insert_with(|| {
            let name = record.get(KEY_STATION_NAME).unwrap().to_string();
            let epa: Option<i32> = match record.get(KEY_STATION_EPA).unwrap() {
                "NULL" => None,
                value => value.parse().ok(),
            };
            let hafas: Option<i32> = match record.get(KEY_STATION_HAFAS).unwrap() {
                "NULL" => None,
                value => value.parse().ok(),
            };
            Stop { epa, name, hafas }
        });

        let table = self.dates.get_mut(date).unwrap();
        table.add_record(record)
    }

    pub fn optimize(&mut self) {
        let mut routes = HashMap::new();
        for timetable in self.dates.values_mut() {
            for train in timetable.trains.values_mut() {
                let stops = std::mem::take(&mut train.stops);

                let idx: i32 = match routes.get(&stops) {
                    Some(i) => *i,
                    None => {
                        let idx = routes.len() as i32;
                        routes.insert(stops, idx);
                        idx
                    }
                };
                train.route.replace(idx);
            }
        }

        self.routes = routes.into_iter().map(|(k, v)| (v, Route(k))).collect()
    }
}

#[derive(Debug, Serialize)]
pub struct Timetable {
    pub trains: HashMap<String, Train>,
}

impl Timetable {
    pub fn new() -> Self {
        Self {
            trains: HashMap::new(),
        }
    }

    pub fn add_record(&mut self, record: &csv::StringRecord) -> Result<(), Error> {
        let train_id = record.get(KEY_TRAIN_NUM).unwrap();
        if !self.trains.contains_key(train_id) {
            let comm_id = record.get(KEY_TRAIN_NUM_COMM).unwrap();
            let name = record.get(KEY_TRAIN_NAME).unwrap();
            let category = record.get(KEY_CATEGORY).unwrap();

            self.trains.insert(
                train_id.to_string(),
                Train::new(
                    train_id.to_string(),
                    comm_id.to_string(),
                    name.to_string(),
                    category.to_string(),
                ),
            );
        }

        let train = self.trains.get_mut(train_id).unwrap();
        train.add_record(record)
    }
}

#[derive(Debug, Serialize)]
pub struct Train {
    pub id: String,
    pub comm: String,
    pub name: String,
    pub category: String,
    pub vehicles: Vec<Vehicle>,
    pub stops: Vec<TrainStop>,
    pub route: Option<i32>,
}

impl Train {
    pub fn new(id: String, comm: String, name: String, category: String) -> Self {
        Self {
            id,
            comm,
            name,
            category,
            vehicles: vec![],
            stops: vec![],
            route: None,
        }
    }

    pub fn add_record(&mut self, record: &csv::StringRecord) -> Result<(), Error> {
        let ord: usize = record.get(KEY_STATION_ORD).unwrap().parse().unwrap();

        let vehicle = record.get(KEY_VEHICLE).unwrap();
        if let Some(last_vehicle) = self.vehicles.last_mut()
            && last_vehicle.class == vehicle
        {
            last_vehicle.to = ord
        } else {
            self.vehicles.push(Vehicle::new(vehicle.to_string(), ord));
        }

        let category = record.get(KEY_CATEGORY).unwrap();
        if category != self.category {
            panic!("woof!! {:#?}", self);
        }

        let stop = TrainStop::parse(record)?;
        self.stops.push(stop);

        Ok(())
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Serialize)]
pub enum EventKind {
    Arrival,
    Departure,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Serialize)]
pub struct Event {
    pub time: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
}

fn new_option(value: &str) -> Option<String> {
    if value.is_empty() || value == "NULL" {
        None
    } else {
        Some(value.to_string())
    }
}

impl Event {
    pub fn parse(kind: EventKind, record: &csv::StringRecord) -> Result<Self, Error> {
        let (time, platform, track) = match kind {
            EventKind::Arrival => (KEY_ARRIVAL, KEY_PLATFORM_ARRIVAL, KEY_TRACK_ARRIVAL),
            EventKind::Departure => (KEY_DEPARTURE, KEY_PLATFORM_DEPARTURE, KEY_TRACK_DEPARTURE),
        };

        let time = record.get(time).ok_or_else(|| error!("time missing"))?;
        let platform = record
            .get(platform)
            .ok_or_else(|| error!("platform missing"))?;
        let track = record.get(track).ok_or_else(|| error!("track missing"))?;

        Ok(Self {
            time: time.to_string(),
            platform: new_option(platform),
            track: new_option(track),
        })
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Serialize)]
pub struct TrainStop {
    pub id: i32,
    pub distance: i32,
    pub passenger: bool,
    pub arrival: Event,
    pub departure: Event,
}

impl TrainStop {
    pub fn parse(record: &csv::StringRecord) -> Result<Self, Error> {
        let id = record
            .get(KEY_STATION_ID)
            .unwrap()
            .parse()
            .map_err(|err| error!("could not parse id: {err}"))?;
        let distance = record
            .get(KEY_DISTANCE)
            .unwrap()
            .parse()
            .map_err(|err| error!("could not parse distance: {err}"))?;
        let passenger = record.get(KEY_STATION_COMMERCIAL).unwrap() == "1";

        let arrival = Event::parse(EventKind::Arrival, record)?;
        let departure = Event::parse(EventKind::Departure, record)?;

        Ok(Self {
            id,
            distance,
            passenger,
            arrival,
            departure,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct Vehicle {
    pub class: String,
    pub from: usize,
    pub to: usize,
}

impl Vehicle {
    pub fn new(class: String, idx: usize) -> Self {
        Self {
            class,
            from: idx,
            to: idx,
        }
    }
}
