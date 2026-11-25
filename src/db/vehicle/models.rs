use diesel::prelude::*;

#[derive(Insertable, Queryable, Selectable, Debug)]
#[diesel(table_name = crate::db::schema::vehicles)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Vehicle {
    pub rowid: i32,
    pub train: String,
    pub class: String,
    pub start: i32,
    pub end: i32,
}

#[derive(Insertable, Debug)]
#[diesel(table_name = crate::db::schema::vehicles)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct NewVehicle<'a> {
    pub train: String,
    pub class: &'a str,
    pub start: i32,
    pub end: i32,
}

impl PartialEq<Vehicle> for NewVehicle<'_> {
    fn eq(&self, other: &Vehicle) -> bool {
        self.train == other.train
            && self.class == other.class
            && self.start == other.start
            && self.end == other.end
    }
}
