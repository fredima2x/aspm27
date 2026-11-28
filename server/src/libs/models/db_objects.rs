use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct DirectUser {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub password_hash: String,

    pub avatar_key: Option<String>,
    pub avatar_v: i64,

    pub soft_delete: bool,
    pub deleted_at: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct DirectChat {
    pub id: Uuid,
    pub chat_name: String,
    pub chat_desc: String,
    pub chat_picture_key: Option<String>,
    pub chat_picture_v: i64,
    pub soft_delete: bool,
    pub deleted_at: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct DirectMessage {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub chat_id: Uuid,
    pub content: String,
    pub soft_delete: bool,
    pub deleted_at: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct BasicUser {
    pub id: Uuid,
    pub username: String,
    pub display_name: String,
    pub avatar_key: Option<String>,
    pub avatar_v: i64,
}

#[derive(Serialize, Deserialize, sqlx::FromRow)]
pub struct BasicChat {
    pub id: Uuid,
    pub chat_name: String,
    pub chat_desc: String,
    pub chat_picture_key: Option<String>,
    pub chat_picture_v: i64,
    pub created_at: String,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct BasicMessage {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub chat_id: Uuid,
    pub content: String,
    pub created_at: String,
}

#[allow(dead_code)]
#[derive(sqlx::FromRow)]
pub struct Session {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub last_update: String,
}

impl From<DirectUser> for BasicUser {
    fn from(user: DirectUser) -> Self {
        BasicUser {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            avatar_key: user.avatar_key,
            avatar_v: user.avatar_v,
        }
    }
}

impl From<DirectChat> for BasicChat {
    fn from(chat: DirectChat) -> Self {
        BasicChat {
            id: chat.id,
            chat_name: chat.chat_name,
            chat_desc: chat.chat_desc,
            chat_picture_key: chat.chat_picture_key,
            chat_picture_v: chat.chat_picture_v,
            created_at: chat.created_at,
        }
    }
}

impl From<DirectMessage> for BasicMessage {
    fn from(message: DirectMessage) -> Self {
        BasicMessage {
            id: message.id,
            owner_id: message.owner_id,
            chat_id: message.chat_id,
            content: message.content,
            created_at: message.created_at,
        }
    }
}
