ALTER TABLE stops RENAME COLUMN name TO kpd_name;
ALTER TABLE stops ADD COLUMN plk_name TEXT;
UPDATE stops SET plk_name = plk_stations.name FROM plk_stations WHERE stops.id = plk_stations.id;

DROP TABLE plk_stations;
