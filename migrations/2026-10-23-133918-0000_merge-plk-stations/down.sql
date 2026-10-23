CREATE TABLE plk_stations (
    id INTEGER NOT NULL PRIMARY KEY,
    name TEXT NOT NULL
);

INSERT INTO plk_stations SELECT id, plk_name AS name FROM stops WHERE plk_name IS NOT NULL;

ALTER TABLE stops RENAME COLUMN kpd_name TO name;
ALTER TABLE stops DROP COLUMN plk_name;
