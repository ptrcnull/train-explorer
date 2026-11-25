use diesel::prelude::*;

#[derive(Insertable, Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::stop_events)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(StopTime, foreign_key = arrival))]
#[diesel(belongs_to(StopTime, foreign_key = departure))]
pub struct StopEvent {
    pub id: i32,
    pub stop_id: i32,
    pub passenger: bool,
    pub arrival: i32,
    pub departure: i32,
}

#[derive(Insertable, Queryable, Selectable, Hash, PartialEq, Eq)]
#[diesel(table_name = crate::db::schema::stop_events)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewStopEvent {
    pub stop_id: i32,
    pub passenger: bool,
    pub arrival: i32,
    pub departure: i32,
}

impl From<&StopEvent> for NewStopEvent {
    fn from(value: &StopEvent) -> Self {
        Self {
            stop_id: value.stop_id,
            passenger: value.passenger,
            arrival: value.arrival,
            departure: value.departure,
        }
    }
}
