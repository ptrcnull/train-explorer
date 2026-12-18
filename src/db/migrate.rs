use diesel_migrations::{
    CombinedMigrationSource, EmbeddedMigrations, MigrationHarness as _, embed_migrations,
};

use crate::error::{Error, error};

use super::Database;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

impl Database {
    pub fn run_migrations(&mut self) -> Result<(), Error> {
        let mut combined_sources = CombinedMigrationSource::default();
        combined_sources.add_source(MIGRATIONS);

        self.conn()?
            .run_pending_migrations(combined_sources)
            .map_err(|err| error!("could not run migrations: {err}"))?;

        Ok(())
    }
}
