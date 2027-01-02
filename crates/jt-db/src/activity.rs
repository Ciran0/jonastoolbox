//! Activity records (progress events of every tool).

use crate::{Db, DbError, DbResult};
use jt_core::{ActivityRecord, NewActivity, ToolId, UserId};
use sqlx::Row;

/// Saves an activity record and returns its id.
pub async fn insert(
    db: &Db,
    user: UserId,
    tool: &ToolId,
    activity: &NewActivity,
    now: i64,
) -> DbResult<i64> {
    let payload =
        serde_json::to_string(&activity.payload).map_err(|e| DbError::Corrupt(e.to_string()))?;
    Ok(sqlx::query(
        "INSERT INTO activity_records (user_id, tool_id, kind, payload, score, duration_ms, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(user.0)
    .bind(tool.as_str())
    .bind(&activity.kind)
    .bind(payload)
    .bind(activity.score)
    .bind(activity.duration_ms)
    .bind(now)
    .fetch_one(db.pool())
    .await?
    .try_get("id")?)
}

/// How many records a user saved in `tool` since the time `since`.
pub async fn count_since(db: &Db, user: UserId, tool: &ToolId, since: i64) -> DbResult<i64> {
    Ok(sqlx::query(
        "SELECT COUNT(*) AS n FROM activity_records
         WHERE user_id = ? AND tool_id = ? AND created_at > ?",
    )
    .bind(user.0)
    .bind(tool.as_str())
    .bind(since)
    .fetch_one(db.pool())
    .await?
    .try_get("n")?)
}

/// Size of everything a user saved in `tool`.
pub async fn stored_bytes(db: &Db, user: UserId, tool: &ToolId) -> DbResult<i64> {
    Ok(sqlx::query(
        "SELECT COALESCE(SUM(octet_length(payload)), 0) AS n FROM activity_records
         WHERE user_id = ? AND tool_id = ?",
    )
    .bind(user.0)
    .bind(tool.as_str())
    .fetch_one(db.pool())
    .await?
    .try_get("n")?)
}

/// All records of `tool` for the given users, oldest first.
pub async fn for_users(db: &Db, users: &[UserId], tool: &ToolId) -> DbResult<Vec<ActivityRecord>> {
    if users.is_empty() {
        return Ok(Vec::new());
    }
    // SQLite has no array binding; ids are integers so a generated placeholder list is safe.
    let placeholders = vec!["?"; users.len()].join(", ");
    let sql = format!(
        "SELECT id, user_id, tool_id, kind, payload, score, duration_ms, created_at
         FROM activity_records WHERE tool_id = ? AND user_id IN ({placeholders}) ORDER BY created_at, id"
    );
    // Audited: only `?` placeholders are interpolated, every value is bound.
    let mut query = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(tool.as_str());
    for u in users {
        query = query.bind(u.0);
    }
    let rows = query.fetch_all(db.pool()).await?;
    rows.iter()
        .map(|r| {
            let payload: String = r.try_get("payload")?;
            let tool: String = r.try_get("tool_id")?;
            Ok(ActivityRecord {
                id: r.try_get("id")?,
                user_id: UserId(r.try_get("user_id")?),
                tool_id: ToolId::new(tool).map_err(|e| DbError::Corrupt(e.to_string()))?,
                kind: r.try_get("kind")?,
                payload: serde_json::from_str(&payload)
                    .map_err(|e| DbError::Corrupt(e.to_string()))?,
                score: r.try_get("score")?,
                duration_ms: r.try_get("duration_ms")?,
                created_at: r.try_get("created_at")?,
            })
        })
        .collect()
}

/// Every record of one user (for data export).
pub async fn all_for_user(db: &Db, user: UserId) -> DbResult<Vec<(String, String, String, i64)>> {
    let rows = sqlx::query("SELECT tool_id, kind, payload, created_at FROM activity_records WHERE user_id = ? ORDER BY created_at")
        .bind(user.0)
        .fetch_all(db.pool())
        .await?;
    rows.iter()
        .map(|r| {
            Ok((
                r.try_get("tool_id")?,
                r.try_get("kind")?,
                r.try_get("payload")?,
                r.try_get("created_at")?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{db, user};
    use jt_core::Role;

    #[tokio::test]
    async fn insert_and_query_records() {
        let db = db().await;
        let a = user(&db, "a", Role::Student).await;
        let b = user(&db, "b", Role::Student).await;
        let tool = ToolId::new("example").expect("valid");
        let other = ToolId::new("other").expect("valid");
        let rec = NewActivity {
            kind: "quiz".into(),
            payload: serde_json::json!({"v": 1, "score": 7}),
            score: Some(0.7),
            duration_ms: Some(1000),
        };
        insert(&db, a, &tool, &rec, 10).await.expect("insert");
        insert(&db, b, &tool, &rec, 11).await.expect("insert");
        insert(&db, a, &other, &rec, 12).await.expect("insert");

        assert_eq!(count_since(&db, a, &tool, 9).await.expect("q"), 1);
        assert_eq!(count_since(&db, a, &tool, 10).await.expect("q"), 0);

        let size = rec.payload.to_string().len() as i64;
        assert_eq!(stored_bytes(&db, a, &tool).await.expect("q"), size);
        assert_eq!(stored_bytes(&db, UserId(999), &tool).await.expect("q"), 0);

        let found = for_users(&db, &[a], &tool).await.expect("q");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].payload["score"], 7);
        assert_eq!(for_users(&db, &[a, b], &tool).await.expect("q").len(), 2);
        assert!(for_users(&db, &[], &tool).await.expect("q").is_empty());
        assert_eq!(all_for_user(&db, a).await.expect("q").len(), 2);
    }
}
