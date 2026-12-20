//! Texts of the shell (everything outside the tools), in French and English.
//!
//! One field per message; `FR` and `EN` must fill every field, so a missing translation
//! does not compile. Tools keep their own texts in their crates.

use jt_core::Lang;
use jt_tool_api::use_lang;

/// Every message of the shell.
#[allow(missing_docs)]
pub struct Texts {
    // Header and layout
    pub nav_classes: &'static str,
    pub nav_tools: &'static str,
    pub logout: &'static str,
    pub banner_local: &'static str,
    pub banner_dev: &'static str,
    pub banner_staging: &'static str,
    pub loading: &'static str,
    pub not_found: &'static str,
    pub forbidden: &'static str,
    pub back_home: &'static str,
    // Login and password
    pub login_title: &'static str,
    pub username: &'static str,
    pub password: &'static str,
    pub sign_in: &'static str,
    pub pw_title: &'static str,
    pub pw_forced: &'static str,
    pub current_password: &'static str,
    pub new_password: &'static str,
    pub confirm_password: &'static str,
    pub save: &'static str,
    pub saved: &'static str,
    pub change_password: &'static str,
    // Student home
    pub home_title: &'static str,
    pub home_empty: &'static str,
    // Teacher dashboard
    pub classes_title: &'static str,
    pub no_classes: &'static str,
    pub class_name: &'static str,
    pub school_year: &'static str,
    pub create_class: &'static str,
    pub students_count: &'static str,
    pub archived: &'static str,
    // Class page
    pub rename: &'static str,
    pub archive: &'static str,
    pub restore: &'static str,
    pub tools_title: &'static str,
    pub tools_hint: &'static str,
    pub students_title: &'static str,
    pub no_students: &'static str,
    pub col_name: &'static str,
    pub col_username: &'static str,
    pub col_last_login: &'static str,
    pub col_status: &'static str,
    pub col_actions: &'static str,
    pub active: &'static str,
    pub inactive: &'static str,
    pub never: &'static str,
    pub reset_password: &'static str,
    pub deactivate: &'static str,
    pub activate: &'static str,
    pub remove_from_class: &'static str,
    pub delete: &'static str,
    pub export: &'static str,
    pub confirm_delete: &'static str,
    pub confirm_remove: &'static str,
    pub confirm_reset: &'static str,
    pub add_students_title: &'static str,
    pub add_students_hint: &'static str,
    pub add_students_button: &'static str,
    pub cards_title: &'static str,
    pub cards_hint: &'static str,
    pub print: &'static str,
    pub close: &'static str,
    pub card_address: &'static str,
    pub progress_title: &'static str,
    pub progress_empty: &'static str,
}

/// French texts (default).
pub const FR: Texts = Texts {
    nav_classes: "Mes classes",
    nav_tools: "Outils",
    logout: "Se déconnecter",
    banner_local: "Environnement local",
    banner_dev: "Environnement de développement — données fictives",
    banner_staging: "Environnement de test (staging) — données fictives",
    loading: "Chargement…",
    not_found: "Cette page n'existe pas.",
    forbidden: "Tu n'as pas accès à cet outil. Demande à ton professeur.",
    back_home: "Retour à l'accueil",
    login_title: "Connexion",
    username: "Nom d'utilisateur",
    password: "Mot de passe",
    sign_in: "Se connecter",
    pw_title: "Changer de mot de passe",
    pw_forced: "Bienvenue ! Choisis maintenant ton propre mot de passe (au moins 8 caractères).",
    current_password: "Mot de passe actuel",
    new_password: "Nouveau mot de passe",
    confirm_password: "Confirme le nouveau mot de passe",
    save: "Enregistrer",
    saved: "Enregistré.",
    change_password: "Changer de mot de passe",
    home_title: "Mes outils",
    home_empty: "Aucun outil n'est encore activé pour ta classe.",
    classes_title: "Mes classes",
    no_classes: "Aucune classe pour l'instant. Crée ta première classe ci-dessous.",
    class_name: "Nom de la classe",
    school_year: "Année scolaire",
    create_class: "Créer la classe",
    students_count: "élèves",
    archived: "archivée",
    rename: "Renommer",
    archive: "Archiver",
    restore: "Restaurer",
    tools_title: "Outils disponibles",
    tools_hint: "Coche les outils que les élèves de cette classe peuvent utiliser.",
    students_title: "Élèves",
    no_students: "Aucun élève dans cette classe.",
    col_name: "Nom",
    col_username: "Identifiant",
    col_last_login: "Dernière connexion",
    col_status: "Statut",
    col_actions: "Actions",
    active: "actif",
    inactive: "désactivé",
    never: "jamais",
    reset_password: "Nouveau mot de passe",
    deactivate: "Désactiver",
    activate: "Réactiver",
    remove_from_class: "Retirer de la classe",
    delete: "Supprimer",
    export: "Exporter",
    confirm_delete: "Supprimer définitivement ce compte et toutes ses données ?",
    confirm_remove: "Retirer cet élève de la classe ? Son compte est conservé.",
    confirm_reset: "Générer un nouveau mot de passe pour cet élève ?",
    add_students_title: "Ajouter des élèves",
    add_students_hint: "Un élève par ligne (prénom et nom). Seuls le prénom et l'initiale du nom sont enregistrés.",
    add_students_button: "Créer les comptes",
    cards_title: "Cartes de connexion",
    cards_hint: "Ces mots de passe ne seront plus affichés : imprime les cartes maintenant.",
    print: "Imprimer",
    close: "Fermer",
    card_address: "Adresse",
    progress_title: "Progression",
    progress_empty: "Active un outil pour voir la progression des élèves.",
};

/// English texts.
pub const EN: Texts = Texts {
    nav_classes: "My classes",
    nav_tools: "Tools",
    logout: "Sign out",
    banner_local: "Local environment",
    banner_dev: "Development environment — fake data",
    banner_staging: "Staging environment — fake data",
    loading: "Loading…",
    not_found: "This page does not exist.",
    forbidden: "You don't have access to this tool. Ask your teacher.",
    back_home: "Back to home",
    login_title: "Sign in",
    username: "Username",
    password: "Password",
    sign_in: "Sign in",
    pw_title: "Change password",
    pw_forced: "Welcome! Now choose your own password (at least 8 characters).",
    current_password: "Current password",
    new_password: "New password",
    confirm_password: "Confirm the new password",
    save: "Save",
    saved: "Saved.",
    change_password: "Change password",
    home_title: "My tools",
    home_empty: "No tool has been enabled for your class yet.",
    classes_title: "My classes",
    no_classes: "No classes yet. Create your first class below.",
    class_name: "Class name",
    school_year: "School year",
    create_class: "Create class",
    students_count: "students",
    archived: "archived",
    rename: "Rename",
    archive: "Archive",
    restore: "Restore",
    tools_title: "Available tools",
    tools_hint: "Tick the tools the students of this class may use.",
    students_title: "Students",
    no_students: "No students in this class.",
    col_name: "Name",
    col_username: "Username",
    col_last_login: "Last sign-in",
    col_status: "Status",
    col_actions: "Actions",
    active: "active",
    inactive: "deactivated",
    never: "never",
    reset_password: "New password",
    deactivate: "Deactivate",
    activate: "Reactivate",
    remove_from_class: "Remove from class",
    delete: "Delete",
    export: "Export",
    confirm_delete: "Permanently delete this account and all its data?",
    confirm_remove: "Remove this student from the class? The account is kept.",
    confirm_reset: "Generate a new password for this student?",
    add_students_title: "Add students",
    add_students_hint: "One student per line (first and last name). Only the first name and the initial of the last name are stored.",
    add_students_button: "Create accounts",
    cards_title: "Login cards",
    cards_hint: "These passwords will not be shown again: print the cards now.",
    print: "Print",
    close: "Close",
    card_address: "Address",
    progress_title: "Progress",
    progress_empty: "Enable a tool to see the students' progress.",
};

/// The texts for a language.
pub fn texts_for(lang: Lang) -> &'static Texts {
    match lang {
        Lang::Fr => &FR,
        Lang::En => &EN,
    }
}

/// The texts in the current UI language.
pub fn use_texts() -> &'static Texts {
    texts_for(use_lang())
}

/// Formats a unix timestamp as a Belgian date (`20/12/2026`), in Belgian winter time.
pub fn format_date(unix: i64) -> String {
    let offset = time::UtcOffset::from_hms(1, 0, 0).unwrap_or(time::UtcOffset::UTC);
    match time::OffsetDateTime::from_unix_timestamp(unix) {
        Ok(t) => {
            let t = t.to_offset(offset);
            format!("{:02}/{:02}/{}", t.day(), u8::from(t.month()), t.year())
        }
        Err(_) => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_dates() {
        assert_eq!(format_date(1_798_761_600), "01/01/2027"); // 2027-01-01T00:00Z
        assert_eq!(format_date(1_798_758_000), "01/01/2027"); // 23:00Z the day before = 00:00 in Brussels
    }
}
