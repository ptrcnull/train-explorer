use diesel::prelude::*;
use serde::Serialize;

#[derive(Insertable, AsChangeset, PartialEq, Eq, Debug)]
#[diesel(table_name = crate::db::schema::trains)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(treat_none_as_default_value = false)]
pub struct TrainRef<'a> {
    pub id: String,
    pub date: &'a str,
    pub number: &'a str,
    pub comm: &'a str,
    pub name: &'a str,
    pub category: &'a str,
    pub route: i32,
}

#[derive(
    Insertable, Queryable, Selectable, Identifiable, AsChangeset, PartialEq, Eq, Debug, Serialize,
)]
#[diesel(table_name = crate::db::schema::trains)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Train {
    pub id: String,
    pub date: String,
    pub number: String,
    pub comm: String,
    pub name: String,
    pub category: String,
    pub route: i32,
}

impl PartialEq<&Train> for TrainRef<'_> {
    fn eq(&self, other: &&Train) -> bool {
        self.id == other.id
            && self.date == other.date
            && self.number == other.number
            && self.comm == other.comm
            && self.name == other.name
            && self.category == other.category
            && self.route == other.route
    }
}
