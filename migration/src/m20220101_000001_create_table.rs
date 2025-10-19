use sea_orm_migration::{prelude::*, schema::*};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Post::Table)
                    .if_not_exists()
                    .col(pk_auto(Post::Id))
                    .col(integer(Post::UserId).not_null())
                    .col(timestamp_with_time_zone(Post::PostAt))
                    .col(integer(Post::Heart).not_null().default(0))
                    .col(array(Post::Tags, ColumnType::Text))
                    .col(string(Post::Text))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(User::Table)
                    .if_not_exists()
                    .col(pk_auto(User::Id))
                    .col(string(User::Name).not_null())
                    .col(string(User::Email).not_null().unique_key())
                    .col(string(User::PasswordHash).not_null())
                    .col(timestamp_with_time_zone(User::CreatedAt).not_null())
                    .to_owned()
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-post-user_id")
                    .to_tbl(User::Table)
                    .to_col(User::Id)
                    .from_tbl(Post::Table)
                    .from_col(Post::UserId)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .table(Post::Table)
                    .name("idx-post-user-id")
                    .col(Post::UserId)
                    .to_owned(),
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // Replace the sample below with your own migration scripts
        todo!();

        manager
            .drop_table(Table::drop().table(Post::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Post {
    Table,
    Id,
    PostAt,
    UserId,
    Text,
    Heart,
    Tags,
}

#[derive(DeriveIden)]
enum User {
    Table,
    Id,
    PasswordHash,
    Name,
    Email,
    CreatedAt,
}
