//! Windows registry read helpers for Freepik Ai Pro 2026.

pub const APP_KEY: &str = "Software\\Freepik\\Freepik Ai Pro 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Freepik Ai Pro 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Freepik Ai Pro 2026") },
        RegValue { name: "Version",     value: String::from("v1.0.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Freepik Ai Pro 2026") },
        RegValue { name: "Publisher",       value: String::from("Freepik") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Freepik Ai Pro 2026\\uninstall.exe\"") },
    ]
}
