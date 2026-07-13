use std::{collections::{HashMap, HashSet}, path::PathBuf};
use serde::Deserialize;

#[derive(Debug)]
struct Connection {
    routes: Vec<Vec<Stop>>,
    deltas: Vec<Vec<Delta>>,

    by_date: HashMap<String, RouteLookup>,
}

#[derive(Debug)]
struct RouteLookup {
    main_idx: usize,
    delta_idx: Option<usize>,
}

impl RouteLookup {
    fn new(main: usize, delta: Option<usize>) -> Self {
        Self {
            main_idx: main,
            delta_idx: delta,
        }
    }
}

impl Connection {
    fn new() -> Self {
        Self {
            routes: Vec::new(),
            deltas: Vec::new(),
            by_date: HashMap::new(),
        }
    }

    fn add(&mut self, date: &str, route: Vec<Stop>) {
        let idx = self.routes.iter().position(|r| r == &route);
        if let Some(idx) = idx {
            self.by_date.insert(date.to_string(), RouteLookup::new(idx, None));
            return;
        }

        let mut deltas = self
            .routes
            .iter()
            .enumerate()
            .map(|(i, full)| (i, delta_from(full, &route)))
            .filter(|d| !d.1.is_empty())
            .collect::<Vec<_>>();
        deltas.sort_by_key(|d| d.1.len());

        let best_delta = deltas.into_iter().next();
        if let Some((from, best_delta)) = best_delta {
            let idx = self.deltas.iter().position(|d| d == &best_delta);
            if let Some(idx) = idx {
                self.by_date.insert(date.to_string(), RouteLookup::new(from, Some(idx)));
                return;
            }

            self.deltas.push(best_delta);
            let idx = self.deltas.len() - 1;
            self.by_date.insert(date.to_string(), RouteLookup::new(from, Some(idx)));
            return;
        }

        self.routes.push(route);
        let idx = self.routes.len() - 1;
        self.by_date.insert(date.to_string(), RouteLookup::new(idx, None));
        return;
    }

    fn get_route_id(&self, date: &str) -> Option<usize> {
        self.by_date.get(date).map(|l| l.main_idx)
    }

    fn get_route(&self, date: &str) -> &Vec<Stop> {
        let lookup = self.by_date.get(date).unwrap();
        let main_route = self.routes.get(lookup.main_idx).unwrap();
        if let Some(delta_idx) = lookup.delta_idx {
            let _delta = self.deltas.get(delta_idx).unwrap();
        };
        // TODO: apply delta
        main_route
    }
}

#[derive(Debug)]
struct Timetable {
    conns: HashMap<String, Connection>,
}

impl Timetable {
    fn new() -> Self {
        Self {
            conns: HashMap::new(),
        }
    }

    fn add(&mut self, date: &str, key: &str, route: Vec<Stop>) {
        if !self.conns.contains_key(key) {
            self.conns.insert(key.to_string(), Connection::new());
        }

        let conn = self.conns.get_mut(key).unwrap();
        conn.add(date, route);
    }
}

fn delta_from(route: &[Stop], other: &[Stop]) -> Vec<Delta> {
    let mut deltas: Vec<Delta> = vec![];

    if route.len() != other.len() {
        // TODO: handle added / removed stops
        return vec![];
    }

    for ((i, stop1), stop2) in route.iter().enumerate().zip(other.iter()) {
        if stop1.id != stop2.id {
            return vec![];
        }

        if stop1.vehicle != stop2.vehicle {
            let mut found = false;
            for delta in deltas.iter_mut() {
                if let Delta::Vehicle { to, vehicle, .. } = delta {
                    if vehicle == &stop2.vehicle && to == &(i - 1) {
                        *to = i;
                        found = true;
                    }
                }
            }
            if !found {
                deltas.push(Delta::Vehicle {
                    from: i,
                    to: i,
                    vehicle: stop2.vehicle.clone(),
                });
            }
        }

        if stop1.arrival != stop2.arrival {
            deltas.push(Delta::Arrival {
                stop: i,
                time: stop2.arrival.clone(),
            })
        }

        if stop1.departure != stop2.departure {
            deltas.push(Delta::Departure {
                stop: i,
                time: stop2.departure.clone(),
            })
        }
    }

    deltas
}

#[derive(PartialEq, Eq, Hash, Debug)]
enum Delta {
    Vehicle {
        from: usize,
        to: usize,
        vehicle: String,
    },
    Arrival {
        stop: usize,
        time: String,
    },
    Departure {
        stop: usize,
        time: String,
    },
    // AddStop {
    //     idx: usize,
    //     stop: Stop,
    // },
    // RemoveStop {
    //     idx: usize,
    // },
}

#[derive(Deserialize, Debug, PartialEq, Eq, Hash)]
struct Stop {
    id: i64,
    passenger: bool,
    name: String,
    vehicle: String,
    arrival: String,
    departure: String,
    distance: Option<i64>,

    platform: Option<String>,
    new_platform: Option<String>,

    track: Option<String>,
    new_track: Option<String>,
}

#[derive(Deserialize, Debug)]
struct Train {
    id: String,
    name: Option<String>,
    number: Option<String>,
    origin: String,
    destination: String,
    category: String,
    stops: Vec<Stop>,
}
