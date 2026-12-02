use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Business, User};

#[model]
pub struct Role {
    pub id: i64,
    pub business_id: Option<i64>,
    pub name: String,
    pub label: String,
    pub is_system: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct Permission {
    pub id: i64,
    pub key: String,
    pub description: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct RolePermission {
    pub id: i64,
    pub role_id: i64,
    pub permission_id: i64,
}

#[model]
pub struct BusinessMember {
    pub id: i64,
    pub business_id: i64,
    pub user_id: Option<i64>,
    pub invited_email: Option<String>,
    pub role_id: i64,
    pub status: String,
    #[serde(skip)]
    pub invitation_token: Option<String>,
    pub joined_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub business: BelongsTo<Business>,
    #[belongs_to]
    pub user: BelongsTo<Option<User>>,
    #[belongs_to]
    pub role: BelongsTo<Role>,
}
