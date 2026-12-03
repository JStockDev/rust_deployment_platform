pub use sea_orm_migration::prelude::*;

mod m20261013_150049_create_user_table;
mod m20261202_113557_profile_picture_path;
mod m20261203_115153_given_name;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261013_150049_create_user_table::Migration),
            Box::new(m20261202_113557_profile_picture_path::Migration),
            Box::new(m20261203_115153_given_name::Migration),
        ]
    }
}
