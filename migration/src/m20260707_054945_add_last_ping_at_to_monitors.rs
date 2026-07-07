use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m
            .alter_table(
                Table::alter()
                    .table(Monitors::Table)
                    .add_column(ColumnDef::new(Alias::new("last_ping_at")).date_time().null())
                    .to_owned()
            )
            .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        m
            .alter_table(
                Table::alter()
                    .table(Monitors::Table)
                    .drop_column(Alias::new("last_ping_at"))
                    .to_owned()
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Monitors {
    Table,
}