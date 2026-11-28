use sqlx::{Row, SqlitePool};

pub async fn setup(pool: SqlitePool) {
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS sessions (
            id            TEXT PRIMARY KEY,
            owner_id      TEXT NOT NULL,
            last_update   TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS users (
            id            TEXT PRIMARY KEY,
            username      VARCHAR(24) NOT NULL UNIQUE,
            display_name  VARCHAR(32) NOT NULL,
            password_hash TINYTEXT NOT NULL,

            avatar_key    TEXT,
            avatar_v      INT NOT NULL DEFAULT 0,

            soft_delete   BOOLEAN NOT NULL DEFAULT FALSE,
            deleted_at    TIMESTAMP NULL DEFAULT NULL,
            created_at    TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at    TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS chats (
            id            TEXT PRIMARY KEY,
            chat_name     VARCHAR(24) NOT NULL,
            chat_desc     TINYTEXT TEXT,
            chat_picture_key TEXT,
            chat_picture_v INT NOT NULL DEFAULT 0,

            soft_delete   BOOLEAN NOT NULL DEFAULT FALSE,
            deleted_at    TIMESTAMP NULL DEFAULT NULL,
            created_at    TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at    TIMESTAMP DEFAULT CURRENT_TIMESTAMP
        )",
    )
    .execute(&pool)
    .await
    .unwrap();

    let chat_columns = sqlx::query("PRAGMA table_info(chats)")
        .fetch_all(&pool)
        .await
        .unwrap();
    let has_picture_key = chat_columns
        .iter()
        .any(|column| column.get::<String, _>("name") == "chat_picture_key");
    let has_picture_version = chat_columns
        .iter()
        .any(|column| column.get::<String, _>("name") == "chat_picture_v");
    if !has_picture_key {
        sqlx::query("ALTER TABLE chats ADD COLUMN chat_picture_key TEXT")
            .execute(&pool)
            .await
            .unwrap();
    }
    if !has_picture_version {
        sqlx::query("ALTER TABLE chats ADD COLUMN chat_picture_v INT NOT NULL DEFAULT 0")
            .execute(&pool)
            .await
            .unwrap();
    }

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS chat_members (
            chat_id TEXT NOT NULL,
            user_id TEXT NOT NULL,

            PRIMARY KEY (chat_id, user_id),

            FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE,
            FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
        )",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS messages (
            id TEXT PRIMARY KEY,
            owner_id TEXT NOT NULL,
            chat_id TEXT NOT NULL,
            content TEXT NOT NULL,

            soft_delete   BOOLEAN NOT NULL DEFAULT FALSE,
            deleted_at    TIMESTAMP NULL DEFAULT NULL,
            created_at    TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at    TIMESTAMP DEFAULT CURRENT_TIMESTAMP,

            FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE,
            FOREIGN KEY (chat_id) REFERENCES chats(id) ON DELETE CASCADE
        )",
    )
    .execute(&pool)
    .await
    .unwrap();

    sqlx::query(
        "CREATE TRIGGER IF NOT EXISTS trg_users_updated_at
         AFTER UPDATE ON users
         BEGIN
             UPDATE users SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
         END",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER IF NOT EXISTS trg_chats_updated_at
         AFTER UPDATE ON chats
         BEGIN
             UPDATE chats SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
         END",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "CREATE TRIGGER IF NOT EXISTS trg_messages_updated_at
         AFTER UPDATE ON messages
         BEGIN
             UPDATE messages SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
         END",
    )
    .execute(&pool)
    .await
    .unwrap();
}

#[cfg(test)]
mod tests {
    use super::setup;
    use sqlx::{Row, sqlite::SqlitePoolOptions};

    #[tokio::test]
    async fn picture_metadata_migration_adds_chat_columns_to_existing_schema() {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::query(
            "CREATE TABLE chats (
                id TEXT PRIMARY KEY,
                chat_name VARCHAR(24) NOT NULL,
                chat_desc TEXT,
                soft_delete BOOLEAN NOT NULL DEFAULT FALSE,
                deleted_at TIMESTAMP NULL DEFAULT NULL,
                created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
                updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
            )",
        )
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO chats (id, chat_name, chat_desc) VALUES ('legacy', 'Legacy', '')")
            .execute(&pool)
            .await
            .unwrap();

        setup(pool.clone()).await;

        let chat = sqlx::query(
            "SELECT id, chat_picture_key, chat_picture_v FROM chats WHERE id = 'legacy'",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(chat.get::<String, _>("id"), "legacy");
        assert_eq!(chat.get::<Option<String>, _>("chat_picture_key"), None);
        assert_eq!(chat.get::<i64, _>("chat_picture_v"), 0);
    }
}
