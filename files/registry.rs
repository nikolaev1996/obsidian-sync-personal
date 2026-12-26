//! Windows registry read helpers for Obsidian Sync Personal.

pub const APP_KEY: &str = "Software\\Obsidian\\Obsidian Sync Personal";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Obsidian Sync Personal";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Obsidian Sync Personal") },
        RegValue { name: "Version",     value: String::from("v1.2.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Obsidian Sync Personal") },
        RegValue { name: "Publisher",       value: String::from("Obsidian") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Obsidian Sync Personal\\uninstall.exe\"") },
    ]
}
