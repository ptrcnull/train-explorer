use diesel::prelude::*;

#[derive(Insertable, Queryable, Selectable, AsChangeset, Identifiable, Debug, PartialEq, Eq)]
#[diesel(table_name = crate::db::schema::stops)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
#[diesel(treat_none_as_default_value = false)]
pub struct Stop {
    pub id: i32,
    pub epa: Option<i32>,
    pub hafas: Option<i32>,
    pub kpd_name: String,
    pub plk_name: Option<String>,
}
