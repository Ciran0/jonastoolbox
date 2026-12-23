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
        "INSERT INTO sessions (token_hash, user_id, created_at, expires_at, last_seen_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(token_hash)
    .bind(user.0)
    .bind(now)
    .bind(expires_at)
    .bind(now)
    .execute(db.pool())
    .await?;
    Ok(())
}

/// How precisely `last_seen_at` is kept, in seconds: avoids a write on every request.
const SEEN_PRECISION: i64 = 60;

/// Returns the active user owning a session that is neither expired nor unused for more
/// than `max_idle_secs`, if any, and notes that the session was used.
pub async fn find_user(
    db: &Db,
    token_hash: &str,
    max_idle_secs: i64,
    now: i64,
) -> DbResult<Option<User>> {
    let row = sqlx::query(
        "SELECT s.user_id, s.last_seen_at FROM sessions s JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = ? AND s.expires_at > ? AND s.last_seen_at > ? AND u.is_active = 1",
    )
    .bind(token_hash)
    .bind(now)
    .bind(now - max_idle_secs)
    .fetch_optional(db.pool())
    .await?;
    let Some(row) = row else { return Ok(None) };
    if row.try_get::<i64, _>("last_seen_at")? <= now - SEEN_PRECISION {
        sqlx::query("UPDATE sessions SET last_seen_at = ? WHERE token_hash = ?")
            .bind(now)
            .bind(token_hash)
            .execute(db.pool())
            .await?;
    }
    Ok(Some(users::get(db, UserId(row.try_get("user_id")?)).await?))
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

/// Deletes the sessions of a user except one (the user changed their own password).
pub async fn delete_others(db: &Db, user: UserId, keep_token_hash: &str) -> DbResult<()> {
    sqlx::query("DELETE FROM sessions WHERE user_id = ? AND token_hash <> ?")
        .bind(user.0)
        .bind(keep_token_hash)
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
            find_user(&db, "h1", 1_000, 150)
                .await
                .expect("q")
                .map(|u| u.username),
            Some("lea".into())
        );
        assert!(
            find_user(&db, "h1", 1_000, 200).await.expect("q").is_none(),
            "expired"
        );
        assert!(
            find_user(&db, "nope", 1_000, 150)
                .await
                .expect("q")
                .is_none()
        );

        delete(&db, "h1").await.expect("delete");
        assert!(find_user(&db, "h1", 1_000, 150).await.expect("q").is_none());

        users::set_active(&db, u, false, 1)
            .await
            .expect("deactivate");
        assert!(
            find_user(&db, "h2", 1_000, 150).await.expect("q").is_none(),
            "inactive users have no session"
        );

        delete_for_user(&db, u).await.expect("delete all");
        create(&db, "h3", u, 100, 120).await.expect("create");
        assert_eq!(delete_expired(&db, 130).await.expect("q"), 1);
    }

    #[tokio::test]
    async fn unused_sessions_end_and_used_ones_stay_open() {
        let db = db().await;
        let u = user(&db, "lea", Role::Student).await;
        create(&db, "h", u, 0, 10_000).await.expect("create");
        for now in [90, 180, 270] {
            let found = find_user(&db, "h", 100, now).await.expect("q");
            assert!(found.is_some(), "used every 90 s: still open at {now}");
        }
        assert!(find_user(&db, "h", 100, 370).await.expect("q").is_none());
    }

    #[tokio::test]
    async fn other_sessions_can_be_closed() {
        let db = db().await;
        let u = user(&db, "lea", Role::Student).await;
        let other = user(&db, "tom", Role::Student).await;
        for (hash, owner) in [("a", u), ("b", u), ("c", other)] {
            create(&db, hash, owner, 0, 1_000).await.expect("create");
        }
        delete_others(&db, u, "a").await.expect("delete");
        for (hash, open) in [("a", true), ("b", false), ("c", true)] {
            let found = find_user(&db, hash, 1_000, 1).await.expect("q");
            assert_eq!(found.is_some(), open, "{hash}");
        }
    }
}
