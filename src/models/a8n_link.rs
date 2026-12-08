//! Link between a standalone account and an a8n Tools account (LINKS-95).
//!
//! Storage only: the PKCE link flow, refresh and UI build on these functions.

use crate::error::AppError;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

/// One `user_a8n_links` row. Not `Serialize`: it holds provider tokens.
#[derive(Debug, Clone, PartialEq, sqlx::FromRow)]
pub struct A8nLink {
    pub user_id: Uuid,
    pub a8n_user_id: Uuid,
    pub email: String,
    pub refresh_token: Option<String>,
    pub access_token: Option<String>,
    pub access_token_expires_at: Option<DateTime<Utc>>,
    pub has_member_access: bool,
    pub linked_at: DateTime<Utc>,
    pub last_refreshed_at: Option<DateTime<Utc>>,
}

/// The values a completed link flow writes.
#[derive(Debug, Clone)]
pub struct NewA8nLink {
    pub a8n_user_id: Uuid,
    pub email: String,
    pub refresh_token: Option<String>,
    pub access_token: Option<String>,
    pub access_token_expires_at: Option<DateTime<Utc>>,
    pub has_member_access: bool,
}

impl A8nLink {
    /// The user's link, if they have one.
    pub async fn get_for_user(pool: &PgPool, user_id: Uuid) -> Result<Option<A8nLink>, AppError> {
        let link = sqlx::query_as::<_, A8nLink>("SELECT * FROM user_a8n_links WHERE user_id = $1")
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
        Ok(link)
    }

    /// Create the user's link, or replace it wholesale when re-linking.
    pub async fn upsert(
        pool: &PgPool,
        user_id: Uuid,
        new: &NewA8nLink,
    ) -> Result<A8nLink, AppError> {
        let link = sqlx::query_as::<_, A8nLink>(
            r#"
            INSERT INTO user_a8n_links (
                user_id, a8n_user_id, email, refresh_token, access_token,
                access_token_expires_at, has_member_access
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (user_id) DO UPDATE SET
                a8n_user_id = EXCLUDED.a8n_user_id,
                email = EXCLUDED.email,
                refresh_token = EXCLUDED.refresh_token,
                access_token = EXCLUDED.access_token,
                access_token_expires_at = EXCLUDED.access_token_expires_at,
                has_member_access = EXCLUDED.has_member_access,
                linked_at = NOW(),
                last_refreshed_at = NULL
            RETURNING *
            "#,
        )
        .bind(user_id)
        .bind(new.a8n_user_id)
        .bind(&new.email)
        .bind(&new.refresh_token)
        .bind(&new.access_token)
        .bind(new.access_token_expires_at)
        .bind(new.has_member_access)
        .fetch_one(pool)
        .await?;
        Ok(link)
    }

    /// Remove the user's link. Returns whether one existed.
    pub async fn delete_for_user(pool: &PgPool, user_id: Uuid) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM user_a8n_links WHERE user_id = $1")
            .bind(user_id)
            .execute(pool)
            .await?;
        Ok(result.rows_affected() > 0)
    }
}
