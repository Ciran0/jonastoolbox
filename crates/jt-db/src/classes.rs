//! Classes and class membership.

use crate::{Db, DbError, DbResult};
use jt_core::{ClassId, ClassInfo, ClassSummary, UserId};
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

fn class_from_row(row: &SqliteRow) -> DbResult<ClassInfo> {
    let archived_at: Option<i64> = row.try_get("archived_at")?;
    Ok(ClassInfo {
        id: ClassId(row.try_get("id")?),
        owner_id: UserId(row.try_get("owner_id")?),
        name: row.try_get("name")?,
        school_year: row.try_get("school_year")?,
        archived: archived_at.is_some(),
    })
}

/// Creates a class owned by `owner`.
pub async fn create(
    db: &Db,
    owner: UserId,
    name: &str,
    school_year: &str,
    now: i64,
) -> DbResult<ClassId> {
    let id = sqlx::query(
        "INSERT INTO classes (owner_id, name, school_year, created_at) VALUES (?, ?, ?, ?) RETURNING id",
    )
    .bind(owner.0)
    .bind(name)
    .bind(school_year)
    .bind(now)
    .fetch_one(db.pool())
    .await?
    .try_get("id")?;
    Ok(ClassId(id))
}

/// Finds a class by id.
pub async fn get(db: &Db, id: ClassId) -> DbResult<ClassInfo> {
    let row = sqlx::query(
        "SELECT id, owner_id, name, school_year, archived_at FROM classes WHERE id = ?",
    )
    .bind(id.0)
    .fetch_one(db.pool())
    .await?;
    class_from_row(&row)
}

/// Classes owned by a teacher with their student counts: active first, then by year and name.
pub async fn list_for_owner(db: &Db, owner: UserId) -> DbResult<Vec<ClassSummary>> {
    let rows = sqlx::query(
        "SELECT c.id, c.owner_id, c.name, c.school_year, c.archived_at,
                (SELECT COUNT(*) FROM class_members m WHERE m.class_id = c.id) AS student_count
         FROM classes c WHERE c.owner_id = ?
         ORDER BY c.archived_at IS NOT NULL, c.school_year DESC, c.name COLLATE NOCASE",
    )
    .bind(owner.0)
    .fetch_all(db.pool())
    .await?;
    rows.iter()
        .map(|r| {
            Ok(ClassSummary {
                class: class_from_row(r)?,
                student_count: r.try_get("student_count")?,
            })
        })
        .collect()
}

/// Renames a class.
pub async fn rename(db: &Db, id: ClassId, name: &str, school_year: &str) -> DbResult<()> {
    let done = sqlx::query("UPDATE classes SET name = ?, school_year = ? WHERE id = ?")
        .bind(name)
        .bind(school_year)
        .bind(id.0)
        .execute(db.pool())
        .await?;
    if done.rows_affected() == 0 {
        Err(DbError::NotFound)
    } else {
        Ok(())
    }
}

/// Archives (`Some(now)`) or restores (`None`) a class.
pub async fn set_archived(db: &Db, id: ClassId, archived_at: Option<i64>) -> DbResult<()> {
    let done = sqlx::query("UPDATE classes SET archived_at = ? WHERE id = ?")
        .bind(archived_at)
        .bind(id.0)
        .execute(db.pool())
        .await?;
    if done.rows_affected() == 0 {
        Err(DbError::NotFound)
    } else {
        Ok(())
    }
}

/// Adds a student to a class (no error if already a member).
pub async fn add_member(db: &Db, class: ClassId, student: UserId) -> DbResult<()> {
    sqlx::query("INSERT OR IGNORE INTO class_members (class_id, student_id) VALUES (?, ?)")
        .bind(class.0)
        .bind(student.0)
        .execute(db.pool())
        .await?;
    Ok(())
}

/// Removes a student from a class.
pub async fn remove_member(db: &Db, class: ClassId, student: UserId) -> DbResult<()> {
    sqlx::query("DELETE FROM class_members WHERE class_id = ? AND student_id = ?")
        .bind(class.0)
        .bind(student.0)
        .execute(db.pool())
        .await?;
    Ok(())
}

/// Is `student` a member of `class`?
pub async fn is_member(db: &Db, class: ClassId, student: UserId) -> DbResult<bool> {
    Ok(
        sqlx::query("SELECT 1 FROM class_members WHERE class_id = ? AND student_id = ?")
            .bind(class.0)
            .bind(student.0)
            .fetch_optional(db.pool())
            .await?
            .is_some(),
    )
}

/// Ids of the classes a student belongs to.
pub async fn classes_of_student(db: &Db, student: UserId) -> DbResult<Vec<ClassInfo>> {
    let rows = sqlx::query(
        "SELECT c.id, c.owner_id, c.name, c.school_year, c.archived_at
         FROM classes c JOIN class_members m ON m.class_id = c.id WHERE m.student_id = ?",
    )
    .bind(student.0)
    .fetch_all(db.pool())
    .await?;
    rows.iter().map(class_from_row).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{class, db, user};
    use jt_core::Role;

    #[tokio::test]
    async fn lists_only_own_classes_with_counts() {
        let db = db().await;
        let t1 = user(&db, "t1", Role::Teacher).await;
        let t2 = user(&db, "t2", Role::Teacher).await;
        let a = class(&db, t1, "B class").await;
        let _b = class(&db, t1, "a class").await;
        let _other = class(&db, t2, "other").await;
        let s = user(&db, "s", Role::Student).await;
        add_member(&db, a, s).await.expect("add");
        add_member(&db, a, s).await.expect("adding twice is fine");

        let list = list_for_owner(&db, t1).await.expect("list");
        let names: Vec<&str> = list.iter().map(|c| c.class.name.as_str()).collect();
        assert_eq!(names, ["a class", "B class"]);
        assert_eq!(list[1].student_count, 1);
    }

    #[tokio::test]
    async fn archive_rename_and_membership() {
        let db = db().await;
        let t = user(&db, "t", Role::Teacher).await;
        let c = class(&db, t, "2B").await;
        let s = user(&db, "s", Role::Student).await;
        add_member(&db, c, s).await.expect("add");
        assert!(is_member(&db, c, s).await.expect("q"));
        assert_eq!(classes_of_student(&db, s).await.expect("q").len(), 1);

        rename(&db, c, "2C", "2027-2028").await.expect("rename");
        set_archived(&db, c, Some(50)).await.expect("archive");
        let info = get(&db, c).await.expect("get");
        assert_eq!((info.name.as_str(), info.archived), ("2C", true));

        remove_member(&db, c, s).await.expect("remove");
        assert!(!is_member(&db, c, s).await.expect("q"));
        assert!(matches!(
            get(&db, ClassId(99)).await,
            Err(DbError::NotFound)
        ));
    }
}
