//! Login, sessions and password changes, end to end through the services.
#![allow(missing_docs, clippy::unwrap_used)]

mod common;

use common::{NOW, TEACHER_PW, world};
use jt_services::{ServiceError, auth, students};

#[tokio::test]
async fn login_opens_a_session_and_logout_closes_it() {
    let w = world().await;
    let s = &w.state;
    let ok = auth::login(s, " JONAS ", TEACHER_PW, "ip", NOW)
        .await
        .unwrap();
    assert_eq!(ok.user.id, w.teacher.id);
    let me = auth::current_user(s, &ok.token, NOW + 10)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(me.username, "jonas");
    assert!(me.last_login_at.is_some());

    assert!(
        auth::current_user(s, &ok.token, NOW + s.session_ttl_secs + 1)
            .await
            .unwrap()
            .is_none(),
        "expired"
    );
    auth::logout(s, &ok.token).await.unwrap();
    assert!(
        auth::current_user(s, &ok.token, NOW + 10)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn wrong_credentials_are_refused_without_saying_why() {
    let w = world().await;
    let s = &w.state;
    for (user, pw) in [("jonas", "wrong"), ("nobody", TEACHER_PW)] {
        assert_eq!(
            auth::login(s, user, pw, "ip", NOW).await.unwrap_err(),
            ServiceError::InvalidCredentials
        );
    }
}

#[tokio::test]
async fn repeated_failures_are_throttled() {
    let w = world().await;
    let s = &w.state;
    for _ in 0..5 {
        let _ = auth::login(s, "jonas", "wrong", "ip", NOW).await;
    }
    // Even the right password is refused while blocked.
    assert_eq!(
        auth::login(s, "jonas", TEACHER_PW, "ip", NOW)
            .await
            .unwrap_err(),
        ServiceError::TooManyAttempts
    );
    // ... and accepted once the window has passed.
    auth::login(s, "jonas", TEACHER_PW, "ip", NOW + 16 * 60)
        .await
        .unwrap();
}

#[tokio::test]
async fn new_student_must_change_password() {
    let w = world().await;
    let s = &w.state;
    let creds = &w.student_creds;
    let ok = auth::login(s, &creds.username, &creds.password, "ip", NOW)
        .await
        .unwrap();
    assert!(ok.user.must_change_password);

    let err = auth::change_password(s, &ok.user, &creds.password, "short", NOW)
        .await
        .unwrap_err();
    assert_eq!(err, ServiceError::Invalid("password_too_short".into()));
    let err = auth::change_password(s, &ok.user, "not-my-password", "long-enough-pw", NOW)
        .await
        .unwrap_err();
    assert_eq!(err, ServiceError::InvalidCredentials);

    auth::change_password(s, &ok.user, &creds.password, "my-new-password", NOW)
        .await
        .unwrap();
    let again = auth::login(s, &creds.username, "my-new-password", "ip", NOW)
        .await
        .unwrap();
    assert!(!again.user.must_change_password);
}

#[tokio::test]
async fn reset_and_deactivation_end_sessions() {
    let w = world().await;
    let s = &w.state;
    let creds = &w.student_creds;
    let session = auth::login(s, &creds.username, &creds.password, "ip", NOW)
        .await
        .unwrap();

    let new_creds = students::reset_password(s, &w.teacher, w.student.id, NOW)
        .await
        .unwrap();
    assert_ne!(new_creds.password, creds.password);
    assert!(
        auth::current_user(s, &session.token, NOW)
            .await
            .unwrap()
            .is_none(),
        "reset signs the student out"
    );
    let session = auth::login(s, &creds.username, &new_creds.password, "ip", NOW)
        .await
        .unwrap();

    students::set_active(s, &w.teacher, w.student.id, false, NOW)
        .await
        .unwrap();
    assert!(
        auth::current_user(s, &session.token, NOW)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        auth::login(s, &creds.username, &new_creds.password, "ip2", NOW)
            .await
            .unwrap_err(),
        ServiceError::InvalidCredentials
    );
}

#[tokio::test]
async fn bulk_creation_shortens_names_and_avoids_collisions() {
    let w = world().await;
    let s = &w.state;
    let created = students::add_students(
        s,
        &w.teacher,
        w.class_a,
        "Léa Dupuis\n\n  Noah Peeters  \nLéa Dumont",
        NOW,
    )
    .await
    .unwrap();
    let pairs: Vec<(&str, &str)> = created
        .iter()
        .map(|c| (c.display_name.as_str(), c.username.as_str()))
        .collect();
    // "lea.d" is taken by the fixture's Léa Dupont.
    assert_eq!(
        pairs,
        [
            ("Léa D.", "lea.d2"),
            ("Noah P.", "noah.p"),
            ("Léa D.", "lea.d3")
        ]
    );
    assert_eq!(
        students::add_students(s, &w.teacher, w.class_a, " \n ", NOW)
            .await
            .unwrap_err(),
        ServiceError::Invalid("no_names".into())
    );
}

#[tokio::test]
async fn teacher_accounts_are_validated() {
    let w = world().await;
    let s = &w.state;
    for (user, pw, code) in [
        ("Bad Name", "long-enough", "invalid_username"),
        ("ok", "short", "password_too_short"),
    ] {
        assert_eq!(
            auth::create_teacher(s, user, "N", pw, NOW)
                .await
                .unwrap_err(),
            ServiceError::Invalid(code.into())
        );
    }
    assert_eq!(
        auth::create_teacher(s, "jonas", "J", TEACHER_PW, NOW)
            .await
            .unwrap_err(),
        ServiceError::Invalid("already_exists".into())
    );
}
