//! Authentication: passwords, login, sessions.
//!
//! Session design (docs/src/security-privacy.md): the cookie holds a random 256-bit token;
//! the database stores only its SHA-256 hash.

use crate::error::{ServiceError, ServiceResult, invalid};
use crate::state::AppState;
use argon2::Argon2;
use argon2::password_hash::{
    PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng,
};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jt_core::password::{MAX_PASSWORD_LEN, PasswordPolicyError, check_password_policy};
use jt_core::{Role, User, UserId, names};
use jt_db::{audit, sessions, users};
use rand::RngCore;
use sha2::{Digest, Sha256};

/// Name of the session cookie.
pub const SESSION_COOKIE: &str = "jt_session";

/// A session unused for this long is closed, whatever its lifetime (shared school PCs).
pub const MAX_IDLE_SECS: i64 = 2 * 3600;

/// Longest username worth looking up; ours are far shorter.
const MAX_USERNAME_LEN: usize = 100;

/// Argon2 uses about 19 MB per password on purpose. Only this many run at once, so a flood
/// of logins waits instead of exhausting the server's memory.
static HASHING: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(4);

/// A hash that is checked when the username is unknown, so that a login takes as long
/// either way and does not reveal which usernames exist.
static DUMMY_HASH: tokio::sync::OnceCell<String> = tokio::sync::OnceCell::const_new();

/// Hashes a password with Argon2id (OWASP default parameters). Runs on a blocking thread.
pub async fn hash_password(password: &str) -> ServiceResult<String> {
    let place = HASHING
        .acquire()
        .await
        .map_err(|_| ServiceError::Internal)?;
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || {
        // Given back when the work ends, even if the browser disconnects.
        let _place = place;
        let salt = SaltString::generate(&mut OsRng);
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|h| h.to_string())
    })
    .await
    .map_err(|_| ServiceError::Internal)?
    .map_err(|e| {
        tracing::error!(error = %e, "password hashing failed");
        ServiceError::Internal
    })
}

/// Checks a password against a stored hash. Runs on a blocking thread.
pub async fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(place) = HASHING.acquire().await else {
        return false;
    };
    let (password, hash) = (password.to_owned(), hash.to_owned());
    tokio::task::spawn_blocking(move || {
        let _place = place;
        PasswordHash::new(&hash)
            .map(|parsed| {
                Argon2::default()
                    .verify_password(password.as_bytes(), &parsed)
                    .is_ok()
            })
            .unwrap_or(false)
    })
    .await
    .unwrap_or(false)
}

/// A fresh random session token (what goes into the cookie).
pub fn new_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// The hash of a token, as stored in the database.
pub fn hash_token(token: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(token.as_bytes()))
}

/// Result of a successful login.
#[derive(Debug, Clone)]
pub struct LoginSuccess {
    /// Token to put in the session cookie.
    pub token: String,
    /// The signed-in user.
    pub user: User,
}

/// Checks credentials and opens a session.
///
/// `client_key` identifies the client for throttling (its IP address, or `"unknown"`).
pub async fn login(
    state: &AppState,
    username: &str,
    password: &str,
    client_key: &str,
    now: i64,
) -> ServiceResult<LoginSuccess> {
    let username = username.trim().to_ascii_lowercase();
    if username.len() > MAX_USERNAME_LEN || password.len() > MAX_PASSWORD_LEN {
        return Err(ServiceError::InvalidCredentials);
    }
    count_attempt(state, &username, client_key, now)?;

    let found = users::find_with_hash(&state.db, &username).await?;
    let hash = match &found {
        Some((_, hash)) => hash.clone(),
        None => DUMMY_HASH
            .get_or_try_init(|| async { hash_password(&new_session_token()).await })
            .await?
            .clone(),
    };
    let right = verify_password(password, &hash).await;
    let user = match found {
        Some((user, _)) if user.is_active && right => user,
        other => {
            // Not the typed username: people type their password there by mistake.
            tracing::info!(user = other.map(|(u, _)| u.id.0), "failed login");
            return Err(ServiceError::InvalidCredentials);
        }
    };

    lock(&state.user_throttle).reset(&username);
    lock(&state.client_throttle).forgive_one(client_key);
    let token = new_session_token();
    sessions::create(
        &state.db,
        &hash_token(&token),
        user.id,
        now,
        now + state.session_ttl_secs,
    )
    .await?;
    users::touch_last_login(&state.db, user.id, now).await?;
    Ok(LoginSuccess { token, user })
}

/// Counts a password attempt, or refuses it when there were too many. Counting comes before
/// checking the password, so that parallel guesses cannot slip past the limit.
fn count_attempt(
    state: &AppState,
    username: &str,
    client_key: &str,
    now: i64,
) -> ServiceResult<()> {
    let mut users = lock(&state.user_throttle);
    let mut clients = lock(&state.client_throttle);
    if users.is_blocked(username, now) || clients.is_blocked(client_key, now) {
        return Err(ServiceError::TooManyAttempts);
    }
    users.record_failure(username, now);
    clients.record_failure(client_key, now);
    Ok(())
}

/// Closes the session of this token (no error if it does not exist).
pub async fn logout(state: &AppState, token: &str) -> ServiceResult<()> {
    sessions::delete(&state.db, &hash_token(token)).await?;
    Ok(())
}

/// Returns the user signed in with this token, if the session is valid.
pub async fn current_user(state: &AppState, token: &str, now: i64) -> ServiceResult<Option<User>> {
    Ok(sessions::find_user(&state.db, &hash_token(token), MAX_IDLE_SECS, now).await?)
}

/// Lets a signed-in user change their own password. Their other sessions are closed; the
/// one of `token` stays open. Wrong current passwords count as failed logins.
pub async fn change_password(
    state: &AppState,
    user: &User,
    token: &str,
    current: &str,
    new: &str,
    now: i64,
) -> ServiceResult<()> {
    let stored = users::password_hash(&state.db, user.id).await?;
    if new.len() > MAX_PASSWORD_LEN {
        return invalid("password_too_long");
    }
    // The user is known here, so there is no address to count against.
    let client = format!("user:{}", user.id.0);
    count_attempt(state, &user.username, &client, now)?;
    if !verify_password(current, &stored).await {
        return Err(ServiceError::InvalidCredentials);
    }
    lock(&state.user_throttle).reset(&user.username);
    lock(&state.client_throttle).reset(&client);
    if current == new {
        return invalid("password_unchanged");
    }
    check_policy(new, &user.username)?;
    let hash = hash_password(new).await?;
    users::set_password(&state.db, user.id, &hash, false, now).await?;
    sessions::delete_others(&state.db, user.id, &hash_token(token)).await?;
    audit::record(
        &state.db,
        Some(user.id),
        "password.changed",
        &serde_json::json!({}),
        now,
    )
    .await?;
    Ok(())
}

/// Creates a teacher account (used by the `create-teacher` CLI command).
pub async fn create_teacher(
    state: &AppState,
    username: &str,
    display_name: &str,
    password: &str,
    now: i64,
) -> ServiceResult<UserId> {
    let username = username.trim().to_ascii_lowercase();
    if username.is_empty() || names::base_username(&username) != username {
        return invalid("invalid_username");
    }
    let display_name = display_name.trim();
    if display_name.is_empty() {
        return invalid("invalid_name");
    }
    check_policy(password, &username)?;
    let id = users::create(
        &state.db,
        &users::NewUser {
            username: username.clone(),
            display_name: display_name.to_string(),
            role: Role::Teacher,
            password_hash: hash_password(password).await?,
            must_change_password: false,
        },
        now,
    )
    .await?;
    audit::record(
        &state.db,
        None,
        "teacher.created",
        &serde_json::json!({ "username": username }),
        now,
    )
    .await?;
    Ok(id)
}

pub(crate) fn check_policy(password: &str, username: &str) -> ServiceResult<()> {
    check_password_policy(password, username).map_err(|e| match e {
        PasswordPolicyError::TooShort => ServiceError::Invalid("password_too_short".into()),
        PasswordPolicyError::TooLong => ServiceError::Invalid("password_too_long".into()),
        PasswordPolicyError::TooCommon => ServiceError::Invalid("password_too_common".into()),
        PasswordPolicyError::EqualsUsername => {
            ServiceError::Invalid("password_equals_username".into())
        }
    })
}

/// Locks a throttle, recovering from a poisoned mutex (a panic elsewhere must not lock
/// everybody out).
fn lock(
    m: &std::sync::Mutex<jt_core::throttle::LoginThrottle>,
) -> std::sync::MutexGuard<'_, jt_core::throttle::LoginThrottle> {
    m.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn hashes_verify_only_the_right_password() {
        let hash = hash_password("correct horse").await.expect("hash");
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password("correct horse", &hash).await);
        assert!(!verify_password("wrong", &hash).await);
        assert!(!verify_password("x", "not a hash").await);
    }

    #[test]
    fn tokens_are_random_and_hashes_stable() {
        let (a, b) = (new_session_token(), new_session_token());
        assert_ne!(a, b);
        assert_eq!(a.len(), 43);
        assert_eq!(hash_token(&a), hash_token(&a));
        assert_ne!(hash_token(&a), a);
    }
}
