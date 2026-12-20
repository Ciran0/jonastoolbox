//! Login sessions. Only a hash of the cookie token is stored, so a leaked database does
//! not let anyone impersonate a signed-in user.

use crate::{Db, DbResult, users};
use jt_core::{User, UserId};
use sqlx::Row;

/// Stores a new session.
pub async fn create(
    db: &Db,
    token_hash: &str,
    user: UserId,
    now: i64,
    expires_at: i64,
) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, created_at, expires_at) VALUES (?, ?, ?, ?)",
    )
    .bind(token_hash)
    .bind(user.0)
    .bind(now)
    .bind(expires_at)
    .execute(db.pool())
    .await?;
    Ok(())
}

/// Returns the active user owning a non-expired session, if any.
pub async fn find_user(db: &Db, token_hash: &str, now: i64) -> DbResult<Option<User>> {
    let row = sqlx::query(
        "SELECT s.user_id FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = ? AND s.expires_at > ? AND u.is_active = 1",
    )
    .bind(token_hash)
    .bind(now)
    .fetch_optional(db.pool())
    .await?;
    match row {
        Some(r) => Ok(Some(users::get(db, UserId(r.try_get("user_id")?)).await?)),
        None => Ok(None),
    }
}

/// Deletes one session (logout).
pub async fn delete(db: &Db, token_hash: &str) -> DbResult<()> {
    sqlx::query("DELETE FROM sessions WHERE token_hash = ?")
        .bind(token_hash)
        .execute(db.pool())
        .await?;
    Ok(())
}

/// Deletes every session of a user (password reset, deactivation).
pub async fn delete_for_user(db: &Db, user: UserId) -> DbResult<()> {
    sqlx::query("DELETE FROM sessions WHERE user_id = ?")
        .bind(user.0)
        .execute(db.pool())
        .await?;
    Ok(())
}

/// Deletes expired sessions; returns how many were removed.
pub async fn delete_expired(db: &Db, now: i64) -> DbResult<u64> {
    Ok(sqlx::query("DELETE FROM sessions WHERE expires_at <= ?")
        .bind(now)
        .execute(db.pool())
        .await?
        .rows_affected())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{db, user};
    use jt_core::Role;

    #[tokio::test]
    async fn session_lifecycle() {
        let db = db().await;
        let u = user(&db, "lea", Role::Student).await;
        create(&db, "h1", u, 100, 200).await.expect("create");
        create(&db, "h2", u, 100, 200).await.expect("create");
        assert_eq!(
            find_user(&db, "h1", 150)
                .await
                .expect("q")
                .map(|u| u.username),
            Some("lea".into())
        );
        assert!(
            find_user(&db, "h1", 200).await.expect("q").is_none(),
            "expired"
        );
        assert!(find_user(&db, "nope", 150).await.expect("q").is_none());

        delete(&db, "h1").await.expect("delete");
        assert!(find_user(&db, "h1", 150).await.expect("q").is_none());

        users::set_active(&db, u, false, 1)
            .await
            .expect("deactivate");
        assert!(
            find_user(&db, "h2", 150).await.expect("q").is_none(),
            "inactive users have no session"
        );

        delete_for_user(&db, u).await.expect("delete all");
        create(&db, "h3", u, 100, 120).await.expect("create");
        assert_eq!(delete_expired(&db, 130).await.expect("q"), 1);
    }
}
