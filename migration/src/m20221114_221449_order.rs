use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Order::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Order::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Order::OrderId).string().not_null())
                    .col(ColumnDef::new(Order::OutOrderId).string().not_null())
                    .col(ColumnDef::new(Order::CreateTime).date_time().not_null())
                    .index(Index::create().col(Order::OrderId).unique())
                    .index(Index::create().col(Order::OutOrderId).unique())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Order::Table).to_owned())
            .await
    }
}

/// Learn more at https://docs.rs/sea-query#iden
#[derive(Iden)]
enum Order {
    Table,
    Id,
    OrderId,
    OutOrderId,
    CreateTime,
}
