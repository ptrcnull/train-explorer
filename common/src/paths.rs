#![allow(non_upper_case_globals)]

#[http_paths::paths]
mod paths {
    static v1_stops_all: &str = "/api/v1/stops";
    static v1_stops_search: &str = "/api/v1/stops/{search}";

    static v1_dates: &str = "/api/v1/dates";
    static v1_dates_date: &str = "/api/v1/dates/{date}";
    static v1_dates_date_train: &str = "/api/v1/dates/{date}/{train}";

    static v1_departures: &str = "/api/v1/departures/{stop}";

    static v1_trains_train: &str = "/api/v1/trains/{train}";
}
