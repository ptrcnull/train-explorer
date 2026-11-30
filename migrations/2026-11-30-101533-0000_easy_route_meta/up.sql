ALTER TABLE routes ADD COLUMN last_stop INTEGER NOT NULL DEFAULT 0;

ALTER TABLE routes ADD COLUMN first_passenger_stop INTEGER NOT NULL DEFAULT 0;
ALTER TABLE routes ADD COLUMN last_passenger_stop INTEGER NOT NULL DEFAULT 0;

UPDATE routes
    SET last_stop = stops.last_stop
    FROM (SELECT route_id, MAX(route_lp) AS last_stop FROM route_stops GROUP BY route_id) AS stops
    WHERE routes.id = stops.route_id;

UPDATE routes
    SET
        first_passenger_stop = stops.first_stop,
        last_passenger_stop = stops.last_stop
    FROM (
        SELECT route_id, MIN(route_lp) AS first_stop, MAX(route_lp) AS last_stop
            FROM route_stops
            INNER JOIN stop_events ON stop_events.id = stop_event AND stop_events.passenger = 1
            GROUP BY route_id
    ) AS stops
    WHERE routes.id = stops.route_id;
