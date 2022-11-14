pub use sea_orm_migration::prelude::*;

mod m20221109_153247_merchant;
mod m20221109_154625_wallet;
mod m20221109_204255_transaction;
mod m20221110_145648_admin;
mod m20221114_221449_order;
mod m20221114_222106_transaction;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20221109_153247_merchant::Migration),
            Box::new(m20221109_154625_wallet::Migration),
            Box::new(m20221109_204255_transaction::Migration),
            Box::new(m20221110_145648_admin::Migration),
            Box::new(m20221114_221449_order::Migration),
            Box::new(m20221114_222106_transaction::Migration),
        ]
    }
}
