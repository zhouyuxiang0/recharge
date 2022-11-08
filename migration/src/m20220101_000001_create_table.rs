use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Merchant::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Merchant::Id)
                            .integer()
                            .not_null()
                            .auto_increment()
                            .primary_key(),
                    )
                    .col(ColumnDef::new(Merchant::Appid).string().not_null())
                    .col(ColumnDef::new(Merchant::Secret).string().not_null())
                    .col(ColumnDef::new(Merchant::CreateTime).string().not_null())
                    .index(Index::create().unique().col(Merchant::Appid))
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        todo!();
    }
}

#[derive(Iden)]
enum Merchant {
    Table,
    Id,
    Appid,
    Secret,
    CreateTime,
}
