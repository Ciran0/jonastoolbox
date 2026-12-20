//! Users table.

use crate::{Db, DbError, DbResult};
use jt_core::{ClassId, Role, User, UserId};
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

/// Data needed to create a user.
#[derive(Debug, Clone)]
pub struct NewUser {
    /// Unique login name.
    pub username: String,
    /// First name + initial.
    pub display_name: String,
    /// Teacher or student.
    pub role: Role,
    /// Argon2id PHC string.
    pub password_hash: String,
    /// Force a password change at next login.
    pub must_change_password: bool,
}

const USER_COLUMNS: &str =
    "id, username, display_name, role, must_change_pw, is_active, last_login_at";

fn user_from_row(row: &SqliteRow) -> DbResult<User> {
    let role: String = row.try_get("role")?;
    Ok(User {
        id: UserId(row.try_get("id")?),
        username: row.try_get("username")?,
        display_name: row.try_get("display_name")?,
        role: Role::from_db_str(&role).ok_or_else(|| DbError::Corrupt(format!("role {role}")))?,
        must_change_password: row.try_get("must_change_pw")?,
        is_active: row.try_get("is_active")?,
        last_login_at: row.try_get("last_login_at")?,
    })
}

/// Inserts a user. Fails with [`DbError::Conflict`] if the username is taken.
pub async fn create(db: &Db, new: &NewUser, now: i64) -> DbResult<UserId> {
    let id = sqlx::query(
        "INSERT INTO users (username, display_name, role, password_hash, must_change_pw, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&new.username)
    .bind(&new.display_name)
    .bind(new.role.as_db_str())
    .bind(&new.password_hash)
    .bind(new.must_change_password)
    .bind(now)
    .bind(now)
    .fetch_one(db.pool())
    .await?
    .try_get("id")?;
    Ok(UserId(id))
}

// Queries below interpolate only the constant column list; every value is bound.

/// Finds a user by id.
pub async fn get(db: &Db, id: UserId) -> DbResult<User> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {USER_COLUMNS} FROM users WHERE id = ?"
    )))
    .bind(id.0)
    .fetch_one(db.pool())
    .await?;
    user_from_row(&row)
}

/// Finds a user and their password hash by username (for login).
pub async fn find_with_hash(db: &Db, username: &str) -> DbResult<Option<(User, String)>> {
    let row = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {USER_COLUMNS}, password_hash FROM users WHERE username = ?"
    )))
    .bind(username)
    .fetch_optional(db.pool())
    .await?;
    row.map(|r| Ok((user_from_row(&r)?, r.try_get("password_hash")?)))
        .transpose()
}

/// Returns the password hash of a user.
pub async fn password_hash(db: &Db, id: UserId) -> DbResult<String> {
    Ok(sqlx::query("SELECT password_hash FROM users WHERE id = ?")
        .bind(id.0)
        .fetch_one(db.pool())
        .await?
        .try_get("password_hash")?)
}

/// Returns every username starting with `prefix` (to pick a free one).
pub async fn usernames_with_prefix(db: &Db, prefix: &str) -> DbResult<Vec<String>> {
    // Escape LIKE wildcards; usernames only contain [a-z0-9.] but be safe.
    let pattern = format!(
        "{}%",
        prefix
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_")
    );
    let rows = sqlx::query("SELECT username FROM users WHERE username LIKE ? ESCAPE '\\'")
        .bind(pattern)
        .fetch_all(db.pool())
        .await?;
    rows.iter().map(|r| Ok(r.try_get("username")?)).collect()
}

/// Replaces a user's password hash.
pub async fn set_password(
    db: &Db,
    id: UserId,
    hash: &str,
    must_change: bool,
    now: i64,
) -> DbResult<()> {
    let done = sqlx::query(
        "UPDATE users SET password_hash = ?, must_change_pw = ?, updated_at = ? WHERE id = ?",
    )
    .bind(hash)
    .bind(must_change)
    .bind(now)
    .bind(id.0)
    .execute(db.pool())
    .await?;
    if done.rows_affected() == 0 {
        Err(DbError::NotFound)
    } else {
        Ok(())
    }
}

/// Activates or deactivates a user.
pub async fn set_active(db: &Db, id: UserId, active: bool, now: i64) -> DbResult<()> {
    let done = sqlx::query("UPDATE users SET is_active = ?, updated_at = ? WHERE id = ?")
        .bind(active)
        .bind(now)
        .bind(id.0)
        .execute(db.pool())
        .await?;
    if done.rows_affected() == 0 {
        Err(DbError::NotFound)
    } else {
        Ok(())
    }
}

/// Changes a user's display name.
pub async fn set_display_name(db: &Db, id: UserId, name: &str, now: i64) -> DbResult<()> {
    let done = sqlx::query("UPDATE users SET display_name = ?, updated_at = ? WHERE id = ?")
        .bind(name)
        .bind(now)
        .bind(id.0)
        .execute(db.pool())
        .await?;
    if done.rows_affected() == 0 {
        Err(DbError::NotFound)
    } else {
        Ok(())
    }
}

/// Records a successful login.
pub async fn touch_last_login(db: &Db, id: UserId, now: i64) -> DbResult<()> {
    sqlx::query("UPDATE users SET last_login_at = ? WHERE id = ?")
        .bind(now)
        .bind(id.0)
        .execute(db.pool())
        .await?;
    Ok(())
}

/// Deletes a user and, through cascades, their memberships, sessions and records.
pub async fn delete(db: &Db, id: UserId) -> DbResult<()> {
    let done = sqlx::query("DELETE FROM users WHERE id = ?")
        .bind(id.0)
        .execute(db.pool())
        .await?;
    if done.rows_affected() == 0 {
        Err(DbError::NotFound)
    } else {
        Ok(())
    }
}

/// Number of teacher accounts.
pub async fn count_teachers(db: &Db) -> DbResult<i64> {
    Ok(
        sqlx::query("SELECT COUNT(*) AS n FROM users WHERE role = 'teacher'")
            .fetch_one(db.pool())
            .await?
            .try_get("n")?,
    )
}

/// Students of a class, sorted by display name.
pub async fn students_of_class(db: &Db, class: ClassId) -> DbResult<Vec<User>> {
    let rows = sqlx::query(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM users u JOIN class_members m ON m.student_id = u.id
         WHERE m.class_id = ? ORDER BY u.display_name COLLATE NOCASE, u.username",
        USER_COLUMNS
            .split(", ")
            .map(|c| format!("u.{c}"))
            .collect::<Vec<_>>()
            .join(", ")
    )))
    .bind(class.0)
    .fetch_all(db.pool())
    .await?;
    rows.iter().map(user_from_row).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{class, db, user};

    #[tokio::test]
    async fn create_and_read_back() {
        let db = db().await;
        let id = user(&db, "lea.d", Role::Student).await;
        let u = get(&db, id).await.expect("get");
        assert_eq!(u.username, "lea.d");
        assert_eq!(u.role, Role::Student);
        assert!(u.must_change_password && u.is_active);
        let (found, hash) = find_with_hash(&db, "lea.d")
            .await
            .expect("query")
            .expect("found");
        assert_eq!(found.id, id);
        assert_eq!(hash, "hash");
        assert!(
            find_with_hash(&db, "nobody")
                .await
                .expect("query")
                .is_none()
        );
    }

    #[tokio::test]
    async fn duplicate_username_is_a_conflict() {
        let db = db().await;
        user(&db, "lea.d", Role::Student).await;
        let again = create(
            &db,
            &NewUser {
                username: "lea.d".into(),
                display_name: "x".into(),
                role: Role::Student,
                password_hash: "h".into(),
                must_change_password: true,
            },
            1,
        )
        .await;
        assert!(matches!(again, Err(DbError::Conflict)));
    }

    #[tokio::test]
    async fn prefix_search_finds_collisions_only() {
        let db = db().await;
        for name in ["lea.d", "lea.d2", "leah.b", "tom.b"] {
            user(&db, name, Role::Student).await;
        }
        let mut found = usernames_with_prefix(&db, "lea.d").await.expect("query");
        found.sort();
        assert_eq!(found, ["lea.d", "lea.d2"]);
    }

    #[tokio::test]
    async fn updates_change_the_user() {
        let db = db().await;
        let id = user(&db, "lea.d", Role::Student).await;
        set_password(&db, id, "new", false, 5).await.expect("pw");
        set_active(&db, id, false, 5).await.expect("active");
        set_display_name(&db, id, "Léa D.", 5).await.expect("name");
        touch_last_login(&db, id, 9).await.expect("login");
        let u = get(&db, id).await.expect("get");
        assert!(!u.must_change_password && !u.is_active);
        assert_eq!(u.display_name, "Léa D.");
        assert_eq!(u.last_login_at, Some(9));
        assert_eq!(password_hash(&db, id).await.expect("hash"), "new");
        assert!(matches!(
            set_active(&db, UserId(999), true, 1).await,
            Err(DbError::NotFound)
        ));
    }

    #[tokio::test]
    async fn class_students_and_delete() {
        let db = db().await;
        let teacher = user(&db, "jonas", Role::Teacher).await;
        let c = class(&db, teacher, "2B").await;
        let s1 = user(&db, "zoe", Role::Student).await;
        let s2 = user(&db, "adam", Role::Student).await;
        crate::classes::add_member(&db, c, s1).await.expect("add");
        crate::classes::add_member(&db, c, s2).await.expect("add");
        let names: Vec<String> = students_of_class(&db, c)
            .await
            .expect("list")
            .into_iter()
            .map(|u| u.username)
            .collect();
        assert_eq!(names, ["adam", "zoe"]);
        delete(&db, s1).await.expect("delete");
        assert_eq!(students_of_class(&db, c).await.expect("list").len(), 1);
        assert_eq!(count_teachers(&db).await.expect("count"), 1);
    }
}
