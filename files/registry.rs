//! Windows registry read helpers for Quicksilver Mac.

pub const APP_KEY: &str = "Software\\Quicksilver\\Quicksilver Mac";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quicksilver Mac";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quicksilver Mac") },
        RegValue { name: "Version",     value: String::from("v4.0.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quicksilver Mac") },
        RegValue { name: "Publisher",       value: String::from("Quicksilver") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quicksilver Mac\\uninstall.exe\"") },
    ]
}
