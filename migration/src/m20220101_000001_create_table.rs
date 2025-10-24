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
                    .col(string(Post::UserPid).not_null())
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
                    .col(string(User::Pid).not_null().unique_key())
                    .col(string(User::Name).not_null())
                    .col(string(User::Email).not_null().unique_key())
                    .col(string(User::Password).not_null())
                    .col(timestamp_with_time_zone(User::CreatedAt).not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Comment::Table)
                    .if_not_exists()
                    .col(pk_auto(Comment::CommentId))
                    .col(big_unsigned(Comment::PostId).not_null())
                    .col(string(Comment::UserPid).not_null())
                    .col(timestamp_with_time_zone(Comment::CommentAt).not_null())
                    .col(string(Comment::Text).not_null())
                    .col(big_unsigned(Comment::Heart).not_null().default(0))
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Repost::Table)
                    .if_not_exists()
                    .col(pk_auto(Repost::Id))
                    .col(big_unsigned(Repost::PostId).not_null())
                    .col(string(Repost::UserPid).not_null())
                    .col(timestamp_with_time_zone(Repost::RepostAt).not_null())
                    .to_owned(),
            )
            .await?;

        manager
            .create_table(
                Table::create()
                    .table(Heart::Table)
                    .if_not_exists()
                    .col(pk_auto(Heart::Id))
                    .col(string(Heart::UserPid).not_null())
                    .col(big_unsigned(Heart::PostId))
                    .col(big_unsigned(Heart::CommentId))
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-post-user_pid")
                    .to_tbl(User::Table)
                    .to_col(User::Pid)
                    .from_tbl(Post::Table)
                    .from_col(Post::UserPid)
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
                    .name("fk-comment-user_pid")
                    .to_tbl(User::Table)
                    .to_col(User::Pid)
                    .from_tbl(Comment::Table)
                    .from_col(Comment::UserPid)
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
                    .name("fk-repost-user_pid")
                    .to_tbl(User::Table)
                    .to_col(User::Pid)
                    .from_tbl(Repost::Table)
                    .from_col(Repost::UserPid)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_foreign_key(
                ForeignKey::create()
                    .name("fk-heart-user_pid")
                    .to_tbl(User::Table)
                    .to_col(User::Pid)
                    .from_tbl(Heart::Table)
                    .from_col(Heart::UserPid)
                    .on_delete(ForeignKeyAction::Cascade)
                    .to_owned(),
            )
            .await?;

        manager
            .create_index(
                Index::create()
                    .table(Post::Table)
                    .name("idx-post-user-pid")
                    .col(Post::UserPid)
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
                    .table(Heart::Table)
                    .to_owned(),
            )
            .await
    }
}

#[derive(DeriveIden)]
enum Post {
    Table,
    Id,
    PostAt,
    UserPid,
    Text,
    Heart,
    Tags,
}

#[derive(DeriveIden)]
enum User {
    Table,
    Id,
    Pid,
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
    UserPid,
    CommentAt,
    Text,
    Heart,
}

#[derive(DeriveIden)]
enum Repost {
    Table,
    Id,
    PostId,
    UserPid,
    RepostAt,
}

#[derive(DeriveIden)]
enum Heart {
    Table,
    Id,
    UserPid,
    PostId,
    CommentId,
}
