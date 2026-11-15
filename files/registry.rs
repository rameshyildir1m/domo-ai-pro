//! Windows registry read helpers for Domo Ai Pro.

pub const APP_KEY: &str = "Software\\Domo\\Domo Ai Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Domo Ai Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Domo Ai Pro") },
        RegValue { name: "Version",     value: String::from("v2.2.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Domo Ai Pro") },
        RegValue { name: "Publisher",       value: String::from("Domo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Domo Ai Pro\\uninstall.exe\"") },
    ]
}
