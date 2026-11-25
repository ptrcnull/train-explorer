use diesel::prelude::Insertable;

#[derive(Insertable)]
#[diesel(table_name = crate::db::schema::kpd_dates)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct KpdDate<'a> {
    pub id: &'a str,
}
