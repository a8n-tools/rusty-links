//! LINKS-95 `user_a8n_links` storage against a real Postgres.

#![cfg(feature = "server")]

mod common;

use chrono::{Duration, Utc};
use rusty_links::models::a8n_link::{A8nLink, NewA8nLink};
use uuid::Uuid;

fn new_link(email: &str, member: bool) -> NewA8nLink {
    NewA8nLink {
        a8n_user_id: Uuid::new_v4(),
        email: email.to_string(),
        refresh_token: Some(format!("refresh-{}", Uuid::new_v4())),
        access_token: Some(format!("access-{}", Uuid::new_v4())),
        access_token_expires_at: Some(Utc::now() + Duration::minutes(5)),
        has_member_access: member,
    }
}

#[tokio::test]
async fn a_user_without_a_link_reads_none() {
    let pool = common::test_pool().await;
    let user = common::new_user(&pool).await;

    let link = A8nLink::get_for_user(&pool, user.id)
        .await
        .expect("the read must run");
    assert!(link.is_none());

    common::delete_user(&pool, user.id).await;
}

#[tokio::test]
async fn upsert_inserts_then_replaces_the_one_row() {
    let pool = common::test_pool().await;
    let user = common::new_user(&pool).await;

    let first = new_link("first@example.com", false);
    let created = A8nLink::upsert(&pool, user.id, &first)
        .await
        .expect("insert");
    assert_eq!(created.a8n_user_id, first.a8n_user_id);
    assert_eq!(created.email, "first@example.com");
    assert!(!created.has_member_access);
    assert_eq!(created.refresh_token, first.refresh_token);

    let second = new_link("second@example.com", true);
    let replaced = A8nLink::upsert(&pool, user.id, &second)
        .await
        .expect("replace");
    assert_eq!(replaced.a8n_user_id, second.a8n_user_id);
    assert_eq!(replaced.email, "second@example.com");
    assert!(replaced.has_member_access);
    assert_eq!(replaced.access_token, second.access_token);

    let read = A8nLink::get_for_user(&pool, user.id)
        .await
        .expect("read")
        .expect("the link must exist");
    assert_eq!(read, replaced);

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_a8n_links WHERE user_id = $1")
        .bind(user.id)
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(
        rows, 1,
        "re-linking replaces the row rather than adding one"
    );

    common::delete_user(&pool, user.id).await;
}

#[tokio::test]
async fn delete_removes_the_link_and_reports_whether_one_existed() {
    let pool = common::test_pool().await;
    let user = common::new_user(&pool).await;
    A8nLink::upsert(&pool, user.id, &new_link("x@example.com", true))
        .await
        .expect("insert");

    assert!(A8nLink::delete_for_user(&pool, user.id)
        .await
        .expect("delete"));
    assert!(A8nLink::get_for_user(&pool, user.id)
        .await
        .expect("read")
        .is_none());
    assert!(!A8nLink::delete_for_user(&pool, user.id)
        .await
        .expect("second delete"));

    common::delete_user(&pool, user.id).await;
}

#[tokio::test]
async fn deleting_the_user_cascades_to_the_link() {
    let pool = common::test_pool().await;
    let user = common::new_user(&pool).await;
    A8nLink::upsert(&pool, user.id, &new_link("y@example.com", false))
        .await
        .expect("insert");

    common::delete_user(&pool, user.id).await;

    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_a8n_links WHERE user_id = $1")
        .bind(user.id)
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(rows, 0);
}
