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
                    .col(unsigned(Post::UserId).not_null())
                    .col(timestamp_with_time_zone(Post::PostAt))
                    .col(big_unsigned(Post::Heart).not_null().default(0))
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
                    .col(string(User::PID).not_null().unique_key())
                    .col(string(User::Name).not_null())
                    .col(string(User::Email).not_null().unique_key())
                    .col(string(User::Password).not_null())
                    .col(timestamp_with_time_zone(User::CreatedAt).not_null())
                    .to_owned()
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Comment::Table)
                    .if_not_exists()
                    .col(pk_auto(Comment::CommentId))
                    .col(big_unsigned(Comment::PostId).not_null())
                    .col(big_unsigned(Comment::UserId).not_null())
                    .col(timestamp_with_time_zone(Comment::CommentAt).not_null())
                    .col(string(Comment::Text).not_null())
                    .col(big_unsigned(Comment::Heart).not_null().default(0))
                    .to_owned()
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Repost::Table)
                    .if_not_exists()
                    .col(pk_auto(Repost::Id))
                    .col(big_unsigned(Repost::PostId).not_null())
                    .col(big_unsigned(Repost::UserId).not_null())
                    .col(timestamp_with_time_zone(Repost::RepostAt).not_null())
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
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-comment-post_id")
                    .to_tbl(Post::Table)
                    .to_col(Post::Id)
                    .from_tbl(Comment::Table)
                    .from_col(Comment::PostId)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-comment-user_id")
                    .to_tbl(User::Table)
                    .to_col(User::Id)
                    .from_tbl(Comment::Table)
                    .from_col(Comment::UserId)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-repost-post_id")
                    .to_tbl(Post::Table)
                    .to_col(Post::Id)
                    .from_tbl(Repost::Table)
                    .from_col(Repost::PostId)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-repost-user_id")
                    .to_tbl(User::Table)
                    .to_col(User::Id)
                    .from_tbl(Repost::Table)
                    .from_col(Repost::UserId)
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
        manager
            .drop_table(
                Table::drop()
                    .table(Post::Table)
                    .table(User::Table)
                    .table(Comment::Table)
                    .table(Repost::Table)
                    .to_owned())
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
    PID,
    Password,
    Name,
    Email,
    CreatedAt,
}

#[derive(DeriveIden)]
enum Comment {
    Table,
    CommentId,
    PostId,
    UserId,
    CommentAt,
    Text,
    Heart,
}

#[derive(DeriveIden)]
enum Repost {
    Table,
    Id,
    PostId,
    UserId,
    RepostAt,
}
