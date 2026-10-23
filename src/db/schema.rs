// @generated automatically by Diesel CLI.

diesel::table! {
    plk_stations (id) {
        id -> Integer,
        name -> Text,
    }
}

diesel::table! {
    route_stops (route_id, route_lp) {
        route_id -> Integer,
        route_lp -> Integer,
        distance -> Integer,
        stop_event -> Integer,
    }
}

diesel::table! {
    routes (id) {
        id -> Integer,
        hash_lo -> Integer,
        hash_hi -> Integer,
    }
}

diesel::table! {
    stop_events (id) {
        id -> Integer,
        stop_id -> Integer,
        passenger -> Bool,
        arrival -> Integer,
        departure -> Integer,
    }
}

diesel::table! {
    stop_times (id) {
        id -> Integer,
        time -> Text,
        platform -> Nullable<Text>,
        track -> Nullable<Text>,
    }
}

diesel::table! {
    stops (id) {
        id -> Integer,
        epa -> Integer,
        hafas -> Integer,
        name -> Text,
    }
}

diesel::table! {
    trains (id) {
        id -> Text,
        date -> Text,
        number -> Text,
        comm -> Text,
        name -> Text,
        category -> Text,
        route -> Integer,
    }
}

diesel::table! {
    vehicles (rowid) {
        rowid -> Integer,
        train -> Text,
        class -> Text,
        start -> Integer,
        end -> Integer,
    }
}

diesel::joinable!(route_stops -> routes (route_id));
diesel::joinable!(route_stops -> stop_events (stop_event));
diesel::joinable!(stop_events -> stops (stop_id));
diesel::joinable!(trains -> routes (route));
diesel::joinable!(vehicles -> trains (train));

diesel::allow_tables_to_appear_in_same_query!(
    plk_stations,
    route_stops,
    routes,
    stop_events,
    stop_times,
    stops,
    trains,
    vehicles,
);
