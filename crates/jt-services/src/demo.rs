//! Demo data for the local, dev and staging environments. Refuses to run in production.
//!
//! Passwords are generated randomly and printed by the CLI: the repository is public, so
//! fixed demo passwords would let anyone into the staging site.

use crate::auth::create_teacher;
use crate::error::{ServiceError, ServiceResult};
use crate::state::{AppState, Environment};
use crate::students::Credentials;
use crate::{classes, students, tools};
use jt_core::ToolId;
use jt_core::password::generate_password;
use jt_db::users;

/// Fake student names (first names common in Belgium, invented initials).
const DEMO_NAMES: &str = "Léa Dubois\nNoah Peeters\nEmma Lambert\nLouis Martin\nOlivia Janssens\n\
Arthur Leroy\nMila Dupont\nJules Maes\nAlice Simon\nVictor Claes";

/// Teacher credentials plus the generated student credentials.
#[derive(Debug, Clone)]
pub struct DemoAccounts {
    /// The demo teacher (`prof`).
    pub teacher: Credentials,
    /// The demo students.
    pub students: Vec<Credentials>,
}

/// Creates a demo teacher `prof`, a class "2e B (démo)" with ten students, and enables the
/// given tools for it. Fails if a `prof` account already exists or in production.
pub async fn seed(
    state: &AppState,
    tool_ids: &[ToolId],
    school_year: &str,
    now: i64,
) -> ServiceResult<DemoAccounts> {
    if state.environment == Environment::Production {
        return Err(ServiceError::Forbidden);
    }
    if users::find_with_hash(&state.db, "prof").await?.is_some() {
        return Err(ServiceError::Invalid("already_seeded".into()));
    }
    let password = generate_password(&mut rand::thread_rng());
    let teacher_id = create_teacher(state, "prof", "Prof Démo", &password, now).await?;
    let teacher = users::get(&state.db, teacher_id).await?;
    let class = classes::create_class(state, &teacher, "2e B (démo)", school_year, now).await?;
    let created = students::add_students(state, &teacher, class, DEMO_NAMES, now).await?;
    for tool in tool_ids {
        tools::set_class_tool(state, &teacher, class, tool, true, now).await?;
    }
    Ok(DemoAccounts {
        teacher: Credentials {
            display_name: teacher.display_name,
            username: teacher.username,
            password,
        },
        students: created,
    })
}
