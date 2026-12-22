//! Which tools each class may use, and each tool's per-class settings (`class_tools`).

use crate::{Db, DbResult};
use jt_core::{ClassId, ToolId, UserId};
use sqlx::Row;

/// Enables or disables a tool for a class.
pub async fn set_enabled(db: &Db, class: ClassId, tool: &ToolId, enabled: bool) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO class_tools (class_id, tool_id, enabled) VALUES (?, ?, ?)
         ON CONFLICT (class_id, tool_id) DO UPDATE SET enabled = excluded.enabled",
    )
    .bind(class.0)
    .bind(tool.as_str())
    .bind(enabled)
    .execute(db.pool())
    .await?;
    Ok(())
}

/// Tools enabled for a class. Unknown ids in the database (a removed tool) are skipped.
pub async fn enabled_for_class(db: &Db, class: ClassId) -> DbResult<Vec<ToolId>> {
    let rows = sqlx::query(
        "SELECT tool_id FROM class_tools WHERE class_id = ? AND enabled = 1 ORDER BY tool_id",
    )
    .bind(class.0)
    .fetch_all(db.pool())
    .await?;
    Ok(rows
        .iter()
        .filter_map(|r| r.try_get::<String, _>("tool_id").ok())
        .filter_map(|id| ToolId::new(id).ok())
        .collect())
}

/// Tools a student may use: enabled in at least one of their non-archived classes.
pub async fn enabled_for_student(db: &Db, student: UserId) -> DbResult<Vec<ToolId>> {
    let rows = sqlx::query(
        "SELECT DISTINCT ct.tool_id FROM class_tools ct
         JOIN class_members m ON m.class_id = ct.class_id
         JOIN classes c ON c.id = ct.class_id
         WHERE m.student_id = ? AND ct.enabled = 1 AND c.archived_at IS NULL
         ORDER BY ct.tool_id",
    )
    .bind(student.0)
    .fetch_all(db.pool())
    .await?;
    Ok(rows
        .iter()
        .filter_map(|r| r.try_get::<String, _>("tool_id").ok())
        .filter_map(|id| ToolId::new(id).ok())
        .collect())
}

/// The settings a class keeps for a tool (a JSON document owned by the tool), or `None`
/// when the teacher never changed them.
pub async fn settings(db: &Db, class: ClassId, tool: &ToolId) -> DbResult<Option<String>> {
    let row = sqlx::query("SELECT settings FROM class_tools WHERE class_id = ? AND tool_id = ?")
        .bind(class.0)
        .bind(tool.as_str())
        .fetch_optional(db.pool())
        .await?;
    Ok(row
        .map(|r| r.try_get::<String, _>("settings"))
        .transpose()?
        .filter(|s| s != "{}"))
}

/// Saves a class's settings for a tool. A class that never had the tool gets a disabled
/// row, so saving settings never grants access.
pub async fn set_settings(db: &Db, class: ClassId, tool: &ToolId, settings: &str) -> DbResult<()> {
    sqlx::query(
        "INSERT INTO class_tools (class_id, tool_id, enabled, settings) VALUES (?, ?, 0, ?)
         ON CONFLICT (class_id, tool_id) DO UPDATE SET settings = excluded.settings",
    )
    .bind(class.0)
    .bind(tool.as_str())
    .bind(settings)
    .execute(db.pool())
    .await?;
    Ok(())
}

/// The settings that apply to a student: those of the first (lowest id) non-archived class
/// of theirs that has the tool enabled. `None` when that class kept the defaults.
pub async fn settings_for_student(
    db: &Db,
    student: UserId,
    tool: &ToolId,
) -> DbResult<Option<String>> {
    let row = sqlx::query(
        "SELECT ct.settings FROM class_tools ct
         JOIN class_members m ON m.class_id = ct.class_id
         JOIN classes c ON c.id = ct.class_id
         WHERE m.student_id = ? AND ct.tool_id = ? AND ct.enabled = 1 AND c.archived_at IS NULL
         ORDER BY ct.class_id LIMIT 1",
    )
    .bind(student.0)
    .bind(tool.as_str())
    .fetch_optional(db.pool())
    .await?;
    Ok(row
        .map(|r| r.try_get::<String, _>("settings"))
        .transpose()?
        .filter(|s| s != "{}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classes;
    use crate::test_support::{class, db, user};
    use jt_core::Role;

    fn tool(id: &str) -> ToolId {
        ToolId::new(id).expect("valid")
    }

    #[tokio::test]
    async fn student_tools_follow_classes() {
        let db = db().await;
        let t = user(&db, "t", Role::Teacher).await;
        let a = class(&db, t, "A").await;
        let b = class(&db, t, "B").await;
        let s = user(&db, "s", Role::Student).await;
        classes::add_member(&db, a, s).await.expect("add");
        classes::add_member(&db, b, s).await.expect("add");

        set_enabled(&db, a, &tool("typing"), true)
            .await
            .expect("set");
        set_enabled(&db, b, &tool("typing"), true)
            .await
            .expect("set");
        set_enabled(&db, b, &tool("circuits"), true)
            .await
            .expect("set");
        assert_eq!(
            enabled_for_student(&db, s).await.expect("q"),
            [tool("circuits"), tool("typing")]
        );

        set_enabled(&db, b, &tool("circuits"), false)
            .await
            .expect("set");
        assert_eq!(
            enabled_for_class(&db, b).await.expect("q"),
            [tool("typing")]
        );

        classes::set_archived(&db, a, Some(1))
            .await
            .expect("archive");
        classes::set_archived(&db, b, Some(1))
            .await
            .expect("archive");
        assert!(
            enabled_for_student(&db, s).await.expect("q").is_empty(),
            "archived classes give no access"
        );
    }

    #[tokio::test]
    async fn settings_are_per_class_and_never_grant_access() {
        let db = db().await;
        let t = user(&db, "t", Role::Teacher).await;
        let a = class(&db, t, "A").await;
        let b = class(&db, t, "B").await;
        let s = user(&db, "s", Role::Student).await;
        classes::add_member(&db, b, s).await.expect("add");
        let memory = tool("memory");

        assert_eq!(settings(&db, a, &memory).await.expect("q"), None);
        set_settings(&db, b, &memory, r#"{"speed":2}"#)
            .await
            .expect("set");
        assert_eq!(
            settings(&db, b, &memory).await.expect("q").as_deref(),
            Some(r#"{"speed":2}"#)
        );
        assert_eq!(settings(&db, a, &memory).await.expect("q"), None);
        // Saved but not enabled: no access, and the student does not get them.
        assert!(enabled_for_class(&db, b).await.expect("q").is_empty());
        assert_eq!(
            settings_for_student(&db, s, &memory).await.expect("q"),
            None
        );

        set_enabled(&db, b, &memory, true).await.expect("set");
        assert_eq!(
            settings_for_student(&db, s, &memory)
                .await
                .expect("q")
                .as_deref(),
            Some(r#"{"speed":2}"#)
        );
        // Enabling keeps the settings.
        set_enabled(&db, b, &memory, false).await.expect("set");
        set_enabled(&db, b, &memory, true).await.expect("set");
        assert_eq!(
            settings(&db, b, &memory).await.expect("q").as_deref(),
            Some(r#"{"speed":2}"#)
        );
    }
}
