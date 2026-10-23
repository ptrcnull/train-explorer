use std::{
    collections::{HashMap, HashSet},
    io::stderr,
    sync::{Mutex, RwLock},
};

use chrono::{Days, Utc};
use rouille::{Request, Response, router};
use rouille_util::try_or_error;

use crate::{
    compat::{JResponse, JStop, JTrain},
    db::{Database, RouteItem, Vehicle},
    error::{Error, bail},
    macros::timed,
};

pub fn run_server(bind: &str) -> Result<(), Error> {
    let server = Server::new()?;

    rouille::start_server(bind, move |request| {
        rouille::log(request, stderr(), || server.serve(request))
    });
}

struct Server {
    cache: RwLock<HashMap<String, JResponse>>,
    database: Mutex<Database>,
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

impl Server {
    fn new() -> Result<Self, Error> {
        let mut db = Database::connect()?;

        let mut cache = HashMap::new();

        let today = Utc::now().date_naive();
        let yesterday = today - Days::new(1);
        let tomorrow = today + Days::new(1);

        for date in [yesterday, today, tomorrow] {
            let trains = get_trains_for_date(&mut db, &date.to_string())?;
            cache.insert(date.to_string(), trains);
        }

        let server = Self {
            cache: RwLock::new(cache),
            database: Mutex::new(db),
        };

        Ok(server)
    }

    fn serve(&self, request: &Request) -> Response {
        router!(request,
            (GET) ["/output/{filename}", filename: String] => {
                self.generate_json(filename.strip_suffix(".json").unwrap_or(&filename))
            },
            (GET) ["/api/dates"] => self.get_date_list(),
            _ => Response::empty_404()
        )
    }

    fn generate_json(&self, filename: &str) -> Response {
        if let Some(resp) = self.cache.read().unwrap().get(filename) {
            return Response::json(&resp);
        }

        let mut db = self.database.lock().unwrap();

        let response = try_or_error!(get_trains_for_date(&mut db, filename));

        Response::json(&response)
    }

    fn get_date_list(&self) -> Response {
        let mut db = self.database.lock().unwrap();
        let mut dates = try_or_error!(db.get_all_dates());
        dates.sort();
        Response::json(&dates)
    }
}
