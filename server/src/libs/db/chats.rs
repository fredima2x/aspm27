use sqlx::SqlitePool;
use uuid::Uuid;

use crate::libs::models::db_objects::{DirectChat, DirectUser};

pub async fn user_get_chats(
    user_id: Uuid,
    pool: SqlitePool,
) -> Result<Vec<DirectChat>, sqlx::Error> {
    sqlx::query_as::<_, DirectChat>(
        r#"
        SELECT c.*
        FROM chats c
        INNER JOIN chat_members cm
            ON c.id = cm.chat_id
        WHERE cm.user_id = ? AND c.soft_delete = FALSE
        "#,
    )
    .bind(user_id)
    .fetch_all(&pool)
    .await
}

pub async fn chat_create(
    chat_name: &str,
    chat_desc: &str,
    pool: SqlitePool,
) -> Result<Uuid, sqlx::Error> {
    let chat_id = Uuid::now_v7();
    sqlx::query("INSERT INTO chats (id, chat_name, chat_desc) VALUES (?, ?, ?)")
        .bind(chat_id)
        .bind(chat_name)
        .bind(chat_desc)
        .execute(&pool)
        .await?;
    Ok(chat_id)
}

///
pub async fn chat_get(chat_id: Uuid, pool: SqlitePool) -> Result<DirectChat, sqlx::Error> {
    sqlx::query_as::<_, DirectChat>("SELECT * FROM chats WHERE id = ? AND soft_delete = FALSE")
        .bind(chat_id)
        .fetch_one(&pool)
        .await
}

#[allow(dead_code)]
pub async fn chat_delete(chat_id: Uuid, pool: SqlitePool) -> Result<(), sqlx::Error> {
    let result = sqlx::query("DELETE FROM chats WHERE id = ?")
        .bind(chat_id)
        .execute(&pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(())
}

pub async fn chat_soft_delete(chat_id: Uuid, pool: SqlitePool) -> Result<(), sqlx::Error> {
    let result = sqlx::query("UPDATE chats SET soft_delete = TRUE, deleted_at = CURRENT_TIMESTAMP WHERE id = ? AND soft_delete = FALSE")
        .bind(chat_id)
        .execute(&pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }
    Ok(())
}

pub async fn chat_add_user(
    chat_id: Uuid,
    user_id: Uuid,
    pool: SqlitePool,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO chat_members (chat_id, user_id) VALUES (?, ?)")
        .bind(chat_id)
        .bind(user_id)
        .execute(&pool)
        .await?;
    Ok(())
}

pub async fn chat_delete_user(
    chat_id: Uuid,
    user_id: Uuid,
    pool: SqlitePool,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM chat_members WHERE chat_id = ? AND user_id = ?")
        .bind(chat_id)
        .bind(user_id)
        .execute(&pool)
        .await?;
    Ok(())
}

pub async fn chat_get_members(
    chat_id: Uuid,
    pool: SqlitePool,
) -> Result<Vec<DirectUser>, sqlx::Error> {
    sqlx::query_as::<_, DirectUser>(
        "SELECT users.* FROM users
         INNER JOIN chat_members ON users.id = chat_members.user_id
         WHERE chat_members.chat_id = ?",
    )
    .bind(chat_id.to_string())
    .fetch_all(&pool)
    .await
}

pub async fn is_user_in_chat(
    chat_id: Uuid,
    user_id: Uuid,
    pool: SqlitePool,
) -> Result<bool, sqlx::Error> {
    let user_chats = user_get_chats(user_id, pool).await;
    match user_chats {
        Ok(msg) => Ok(msg.iter().any(|chat| chat.id == chat_id)),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod picture_tests {
    use super::{chat_create, chat_get, chat_set_picture};
    use crate::libs::db::setup::setup;
    use sqlx::sqlite::SqlitePoolOptions;

    #[tokio::test]
    async fn chat_picture_mutations_increment_version_and_clear_key() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        setup(pool.clone()).await;
        let chat_id = chat_create("Picture Chat", "", pool.clone()).await.unwrap();

        let uploaded_version = chat_set_picture(chat_id, Some("opaque-key"), pool.clone())
            .await
            .unwrap();
        let uploaded_chat = chat_get(chat_id, pool.clone()).await.unwrap();
        assert_eq!(uploaded_version, 1);
        assert_eq!(
            uploaded_chat.chat_picture_key.as_deref(),
            Some("opaque-key")
        );

        let removed_version = chat_set_picture(chat_id, None, pool.clone()).await.unwrap();
        let removed_chat = chat_get(chat_id, pool).await.unwrap();
        assert_eq!(removed_version, 2);
        assert_eq!(removed_chat.chat_picture_key, None);
    }
}

pub async fn chat_set_picture(
    chat_id: Uuid,
    key: Option<&str>,
    pool: SqlitePool,
) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "UPDATE chats SET chat_picture_key = ?, chat_picture_v = chat_picture_v + 1 WHERE id = ? AND soft_delete = FALSE RETURNING chat_picture_v",
    )
    .bind(key)
    .bind(chat_id)
    .fetch_one(&pool)
    .await
}

pub async fn update_chat(
    chat_id: Uuid,
    chat_name: &str,
    chat_desc: &str,
    pool: SqlitePool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE chats SET chat_name = ?, chat_desc = ? WHERE id = ? AND soft_delete = FALSE",
    )
    .bind(chat_name)
    .bind(chat_desc)
    .bind(chat_id)
    .execute(&pool)
    .await?;
    Ok(())
}
