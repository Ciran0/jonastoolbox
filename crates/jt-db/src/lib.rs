//! Database access for JonasToolbox.
//!
//! This is the only crate that contains SQL. It opens the SQLite database, runs the
//! embedded migrations (`/migrations`) and exposes one repository module per table group.
//! Functions take plain values (ids, timestamps) and return `jt-core` types; they make no
//! permission decisions — that is the job of `jt-services`.
//!
//! Every query is exercised by the tests at the bottom of each module, against a fresh
//! in-memory database.

pub mod activity;
pub mod audit;
pub mod classes;
pub mod sessions;
pub mod tools;
pub mod users;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use std::str::FromStr;

/// Errors returned by the repositories.
#[derive(Debug, thiserror::Error)]
pub enum DbError {
    /// A row that was expected does not exist.
    #[error("not found")]
    NotFound,
    /// A uniqueness constraint was violated (e.g. username already taken).
    #[error("already exists")]
    Conflict,
    /// The stored data could not be decoded into a domain type.
    #[error("corrupt data: {0}")]
    Corrupt(String),
    /// Any other database error.
    #[error("database error: {0}")]
    Sqlx(sqlx::Error),
    /// Applying migrations failed.
    #[error("migration error: {0}")]
    Migrate(#[from] sqlx::migrate::MigrateError),
}

impl From<sqlx::Error> for DbError {
    fn from(e: sqlx::Error) -> Self {
        match &e {
            sqlx::Error::RowNotFound => DbError::NotFound,
            sqlx::Error::Database(db) if db.is_unique_violation() => DbError::Conflict,
            _ => DbError::Sqlx(e),
        }
    }
}

/// Result type of this crate.
pub type DbResult<T> = Result<T, DbError>;

/// A handle to the database. Cheap to clone (it wraps a connection pool).
#[derive(Debug, Clone)]
pub struct Db {
    pool: SqlitePool,
}

impl Db {
    /// Opens (creating if needed) the database at `url`, e.g. `sqlite://data/dev.sqlite`,
    /// and applies pending migrations.
    pub async fn connect(url: &str) -> DbResult<Self> {
        let options = SqliteConnectOptions::from_str(url)?
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .synchronous(SqliteSynchronous::Normal)
            .foreign_keys(true)
            // Overwrite deleted rows: an erased student must not linger in free pages.
            .pragma("secure_delete", "ON")
            .busy_timeout(std::time::Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(8)
            .connect_with(options)
            .await?;
        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    /// Opens a fresh, migrated in-memory database (for tests).
    ///
    /// The pool is limited to one connection because every SQLite in-memory connection
    /// is a separate database.
    pub async fn in_memory() -> DbResult<Self> {
        let options = SqliteConnectOptions::from_str("sqlite::memory:")?.foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_with(options)
            .await?;
        let db = Self { pool };
        db.migrate().await?;
        Ok(db)
    }

    /// Applies the migrations embedded at compile time from `/migrations`.
    async fn migrate(&self) -> DbResult<()> {
        sqlx::migrate!("../../migrations").run(&self.pool).await?;
        Ok(())
    }

    /// Checks that the database answers (used by `/health`).
    pub async fn ping(&self) -> DbResult<()> {
        sqlx::query("SELECT 1").execute(&self.pool).await?;
        Ok(())
    }

    /// Writes a consistent copy of the database to `path` (SQLite `VACUUM INTO`), safe to
    /// run while the app is serving requests. Used by the nightly backup.
    pub async fn backup_to(&self, path: &std::path::Path) -> DbResult<()> {
        let target = path.to_string_lossy().to_string();
        if path.exists() {
            std::fs::remove_file(path)
                .map_err(|e| DbError::Corrupt(format!("cannot replace {target}: {e}")))?;
        }
        sqlx::query("VACUUM INTO ?")
            .bind(target)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// The underlying pool, for repository modules.
    pub(crate) fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

#[cfg(test)]
pub(crate) mod test_support {
    //! Helpers shared by the repository tests.
    use super::*;
    use jt_core::{ClassId, Role, UserId};

    pub async fn db() -> Db {
        Db::in_memory().await.expect("in-memory database")
    }

    pub async fn user(db: &Db, username: &str, role: Role) -> UserId {
        users::create(
            db,
            &users::NewUser {
                username: username.into(),
                display_name: username.into(),
                role,
                password_hash: "hash".into(),
                must_change_password: true,
            },
            100,
        )
        .await
        .expect("create user")
    }

    pub async fn class(db: &Db, owner: UserId, name: &str) -> ClassId {
        classes::create(db, owner, name, "2026-2027", 100)
            .await
            .expect("create class")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrations_apply_and_ping_works() {
        let db = Db::in_memory().await.expect("db");
        db.ping().await.expect("ping");
    }

    #[tokio::test]
    async fn file_database_is_created_and_reopened() {
        let dir = std::env::temp_dir().join(format!("jt-db-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let url = format!("sqlite://{}", dir.join("test.sqlite").display());
        Db::connect(&url).await.expect("create");
        let db = Db::connect(&url)
            .await
            .expect("reopen (migrations already applied)");
        crate::test_support::user(&db, "kept", jt_core::Role::Student).await;

        let backup = dir.join("backup.sqlite");
        db.backup_to(&backup).await.expect("backup");
        db.backup_to(&backup)
            .await
            .expect("backup again (replaces the file)");
        let restored = Db::connect(&format!("sqlite://{}", backup.display()))
            .await
            .expect("open backup");
        assert!(
            users::find_with_hash(&restored, "kept")
                .await
                .expect("query")
                .is_some()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
