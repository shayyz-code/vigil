#![allow(elided_lifetimes_in_paths)]
#![allow(clippy::wildcard_imports)]
pub use sea_orm_migration::prelude::*;
mod m20220101_000001_users;

mod m20260707_053244_monitors;
mod m20260707_054945_add_last_ping_at_to_monitors;
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20220101_000001_users::Migration),
            Box::new(m20260707_053244_monitors::Migration),
            Box::new(m20260707_054945_add_last_ping_at_to_monitors::Migration),
            // inject-above (do not remove this comment)
        ]
    }
}