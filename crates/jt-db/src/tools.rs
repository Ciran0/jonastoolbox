//! Which tools each class may use (`class_tools`).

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
}
