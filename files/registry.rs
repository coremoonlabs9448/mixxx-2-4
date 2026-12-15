//! Windows registry read helpers for Mixxx 2 4.

pub const APP_KEY: &str = "Software\\Mixxx\\Mixxx 2 4";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Mixxx 2 4";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Mixxx 2 4") },
        RegValue { name: "Version",     value: String::from("v1.0.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Mixxx 2 4") },
        RegValue { name: "Publisher",       value: String::from("Mixxx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Mixxx 2 4\\uninstall.exe\"") },
    ]
}
