DELETE FROM vehicles WHERE rowid NOT IN (SELECT MIN(rowid) FROM vehicles GROUP BY train, start);
DELETE FROM vehicles WHERE rowid NOT IN (SELECT MIN(rowid) FROM vehicles GROUP BY train, end);

CREATE UNIQUE INDEX vehicle_uniq_start ON vehicles(train, start);
CREATE UNIQUE INDEX vehicle_uniq_end ON vehicles(train, end);
