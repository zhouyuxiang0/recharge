use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Transaction::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Transaction::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Transaction::WalletId).integer().not_null())
                    .index(Index::create().col(Transaction::WalletId))
                    .col(
                        ColumnDef::new(Transaction::Amount)
                            .decimal()
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Transaction::Rate)
                            .decimal()
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Transaction::Discount)
                            .decimal()
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Transaction::ActAmount)
                            .decimal()
                            .decimal_len(10, 2)
                            .not_null(),
                    )
                    .col(ColumnDef::new(Transaction::Type).tiny_integer().not_null())
                    .col(
                        ColumnDef::new(Transaction::CreateTime)
                            .date_time()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Transaction::Table).to_owned())
            .await
    }
}

/// Learn more at https://docs.rs/sea-query#iden
#[derive(Iden)]
enum Transaction {
    Table,
    Id,
    WalletId,
    Amount,
    Rate,
    Discount,
    ActAmount,
    Type,
    CreateTime,
}
