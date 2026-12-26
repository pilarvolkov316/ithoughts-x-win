//! Windows registry read helpers for Ithoughts X Win.

pub const APP_KEY: &str = "Software\\Ithoughts\\Ithoughts X Win";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ithoughts X Win";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ithoughts X Win") },
        RegValue { name: "Version",     value: String::from("v3.9.24") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ithoughts X Win") },
        RegValue { name: "Publisher",       value: String::from("Ithoughts") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ithoughts X Win\\uninstall.exe\"") },
    ]
}
