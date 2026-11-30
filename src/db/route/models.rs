use diesel::prelude::*;

#[derive(Insertable, Queryable, Selectable, Debug)]
#[diesel(table_name = crate::db::schema::routes)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Route {
    pub id: i32,
    pub hash_lo: i32,
    pub hash_hi: i32,

    pub last_stop: i32,
    pub first_passenger_stop: i32,
    pub last_passenger_stop: i32,
}

impl PartialEq<NewRoute> for Route {
    fn eq(&self, other: &NewRoute) -> bool {
        self.hash_hi == other.hash_hi && self.hash_lo == other.hash_lo
    }
}

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::routes)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewRoute {
    pub hash_lo: i32,
    pub hash_hi: i32,

    pub last_stop: i32,
    pub first_passenger_stop: i32,
    pub last_passenger_stop: i32,
}

#[derive(Insertable, Queryable, Selectable)]
#[diesel(table_name = crate::db::schema::route_stops)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(belongs_to(Route))]
#[diesel(belongs_to(StopEvent, foreign_key = stop_event))]
pub struct RouteStop {
    pub route_id: i32,
    pub route_lp: i32,
    pub distance: i32,
    pub stop_event: i32,
}
