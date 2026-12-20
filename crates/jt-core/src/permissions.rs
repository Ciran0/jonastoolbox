//! Who may do what. Pure decisions; the data is loaded by `jt-services`.
//!
//! Every server-side entry point calls one of these through the services layer.
//! See `docs/src/architecture.md#access-control`.

use crate::class::ClassInfo;
use crate::ids::ToolId;
use crate::user::{Role, User};

/// May `user` open tool `tool`, given the tools enabled in the user's active classes?
///
/// Teachers may open every tool (to prepare lessons); inactive users nothing.
pub fn can_use_tool(user: &User, enabled_tools: &[ToolId], tool: &ToolId) -> bool {
    if !user.is_active {
        return false;
    }
    match user.role {
        Role::Teacher => true,
        Role::Student => enabled_tools.contains(tool),
    }
}

/// May `user` manage `class` (students, tool access, statistics)?
pub fn can_manage_class(user: &User, class: &ClassInfo) -> bool {
    user.is_active && user.role == Role::Teacher && class.owner_id == user.id
}

/// May `user` see the teacher area at all?
pub fn can_access_teacher_area(user: &User) -> bool {
    user.is_active && user.role == Role::Teacher
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::{ClassId, UserId};

    fn user(id: i64, role: Role, active: bool) -> User {
        User {
            id: UserId(id),
            username: format!("u{id}"),
            display_name: format!("U{id}"),
            role,
            must_change_password: false,
            is_active: active,
            last_login_at: None,
        }
    }

    fn class(owner: i64) -> ClassInfo {
        ClassInfo {
            id: ClassId(1),
            owner_id: UserId(owner),
            name: "2B".into(),
            school_year: "2026-2027".into(),
            archived: false,
        }
    }

    fn tool(id: &str) -> ToolId {
        ToolId::new(id).expect("valid test id")
    }

    #[test]
    fn students_only_use_enabled_tools() {
        let student = user(2, Role::Student, true);
        let enabled = [tool("typing")];
        assert!(can_use_tool(&student, &enabled, &tool("typing")));
        assert!(!can_use_tool(&student, &enabled, &tool("circuits")));
    }

    #[test]
    fn teachers_use_every_tool_and_inactive_users_none() {
        assert!(can_use_tool(
            &user(1, Role::Teacher, true),
            &[],
            &tool("circuits")
        ));
        assert!(!can_use_tool(
            &user(2, Role::Student, false),
            &[tool("typing")],
            &tool("typing")
        ));
        assert!(!can_use_tool(
            &user(1, Role::Teacher, false),
            &[],
            &tool("typing")
        ));
    }

    #[test]
    fn only_the_owner_manages_a_class() {
        assert!(can_manage_class(&user(1, Role::Teacher, true), &class(1)));
        assert!(!can_manage_class(&user(3, Role::Teacher, true), &class(1)));
        assert!(!can_manage_class(&user(1, Role::Student, true), &class(1)));
        assert!(!can_manage_class(&user(1, Role::Teacher, false), &class(1)));
    }

    #[test]
    fn teacher_area_is_for_active_teachers() {
        assert!(can_access_teacher_area(&user(1, Role::Teacher, true)));
        assert!(!can_access_teacher_area(&user(2, Role::Student, true)));
        assert!(!can_access_teacher_area(&user(1, Role::Teacher, false)));
    }
}
