//! Windows registry read helpers for Prodad Mercalli V6.

pub const APP_KEY: &str = "Software\\Prodad\\Prodad Mercalli V6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Prodad Mercalli V6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Prodad Mercalli V6") },
        RegValue { name: "Version",     value: String::from("v1.4.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Prodad Mercalli V6") },
        RegValue { name: "Publisher",       value: String::from("Prodad") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Prodad Mercalli V6\\uninstall.exe\"") },
    ]
}
