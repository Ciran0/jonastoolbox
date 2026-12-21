//! Audit log of teacher actions (account changes, tool access, exports, deletions).

use crate::{Db, DbResult};
use jt_core::UserId;
use sqlx::Row;

/// Appends an entry to the audit log.
pub async fn record(
    db: &Db,
    actor: Option<UserId>,
    action: &str,
    details: &serde_json::Value,
    now: i64,
) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO audit_log (actor_id, action, details, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(actor.map(|a| a.0))
    .bind(action)
    .bind(details.to_string())
    .bind(now)
    .execute(db.pool())
    .await?;
    Ok(())
}

/// The most recent actions (newest first), as `(action, details, created_at)`.
pub async fn recent(db: &Db, limit: i64) -> DbResult<Vec<(String, String, i64)>> {
    let rows =
        sqlx::query("SELECT action, details, created_at FROM audit_log ORDER BY id DESC LIMIT ?")
            .bind(limit)
            .fetch_all(db.pool())
            .await?;
    rows.iter()
        .map(|r| {
            Ok((
                r.try_get("action")?,
                r.try_get("details")?,
                r.try_get("created_at")?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::db;

    #[tokio::test]
    async fn records_are_listed_newest_first() {
        let db = db().await;
        record(&db, None, "a", &serde_json::json!({}), 1)
            .await
            .expect("r");
        record(&db, None, "b", &serde_json::json!({"x": 1}), 2)
            .await
            .expect("r");
        let list = recent(&db, 10).await.expect("q");
        assert_eq!(list[0].0, "b");
        assert_eq!(list.len(), 2);
    }
}
