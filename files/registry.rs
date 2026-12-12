//! Windows registry read helpers for Thinkbox Deadline.

pub const APP_KEY: &str = "Software\\Thinkbox\\Thinkbox Deadline";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Thinkbox Deadline";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Thinkbox Deadline") },
        RegValue { name: "Version",     value: String::from("v1.2.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Thinkbox Deadline") },
        RegValue { name: "Publisher",       value: String::from("Thinkbox") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Thinkbox Deadline\\uninstall.exe\"") },
    ]
}
