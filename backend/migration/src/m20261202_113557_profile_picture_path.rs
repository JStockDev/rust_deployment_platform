use sea_orm_migration::prelude::*;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261202_113557_profile_picture_path"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                TableAlterStatement::new()
                    .table("users")
                    .add_column_if_not_exists(
                        ColumnDef::new("profile_picture_path")
                            .string()
                            .not_null()
                            .default(""),
                    )
                    .take(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .alter_table(
                TableAlterStatement::new()
                    .table("users")
                    .drop_column_if_exists("profile_picture_path")
                    .take(),
            )
            .await
    }
}
