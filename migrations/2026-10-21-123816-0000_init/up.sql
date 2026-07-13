CREATE TABLE routes (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    hash_lo INTEGER NOT NULL,
    hash_hi INTEGER NOT NULL
);

CREATE UNIQUE INDEX routes_hash ON routes(hash_lo, hash_hi);

CREATE TABLE stops (
    id INTEGER NOT NULL PRIMARY KEY,
    epa INTEGER NOT NULL,
    hafas INTEGER NOT NULL,
    name TEXT NOT NULL
);

CREATE TABLE stop_times (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,

    time TEXT NOT NULL,
    platform TEXT,
    track TEXT
);

CREATE TABLE stop_events (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,

    stop_id INTEGER NOT NULL,
    passenger BOOLEAN NOT NULL,
    arrival INTEGER NOT NULL,
    departure INTEGER NOT NULL,
    FOREIGN KEY(stop_id) REFERENCES stops(id),
    FOREIGN KEY(arrival) REFERENCES stop_times(id),
    FOREIGN KEY(departure) REFERENCES stop_times(id)
);

CREATE TABLE route_stops (
    route_id INTEGER NOT NULL,
    route_lp INTEGER NOT NULL,
    distance INTEGER NOT NULL,
    stop_event INTEGER NOT NULL,
    FOREIGN KEY(route_id) REFERENCES routes(id),
    FOREIGN KEY(stop_event) REFERENCES stop_events(id),
    PRIMARY KEY (route_id, route_lp)
);

CREATE TABLE trains (
    id TEXT NOT NULL PRIMARY KEY,
    date TEXT NOT NULL,
    number TEXT NOT NULL,
    comm TEXT NOT NULL,
    name TEXT NOT NULL,
    category TEXT NOT NULL,
    route INTEGER NOT NULL,
    FOREIGN KEY(route) REFERENCES routes(id)
);

CREATE TABLE vehicles (
    train TEXT NOT NULL,
    class TEXT NOT NULL,
    start INTEGER NOT NULL,
    end INTEGER NOT NULL,
    FOREIGN KEY(train) REFERENCES trains(id)
);
