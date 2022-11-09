use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Wallet::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Wallet::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(
                        ColumnDef::new(Wallet::MerchantId)
                            .integer()
                            .not_null()
                            .unique_key(),
                    )
                    .col(
                        ColumnDef::new(Wallet::Balance)
                            .decimal()
                            .decimal_len(10, 2)
                            .not_null()
                            .default(Value::Int(Option::Some(0))),
                    )
                    .col(
                        ColumnDef::new(Wallet::Rate)
                            .decimal()
                            .decimal_len(10, 2)
                            .not_null()
                            .default(Value::Int(Option::Some(1))),
                    )
                    .col(ColumnDef::new(Wallet::CreateTime).date_time().not_null())
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Wallet::Table).to_owned())
            .await
    }
}

/// Learn more at https://docs.rs/sea-query#iden
#[derive(Iden)]
enum Wallet {
    Table,
    Id,
    MerchantId,
    Balance,
    Rate,
    CreateTime,
}
