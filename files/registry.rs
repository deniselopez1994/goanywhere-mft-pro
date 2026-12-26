//! Windows registry read helpers for Goanywhere Mft Pro.

pub const APP_KEY: &str = "Software\\Goanywhere\\Goanywhere Mft Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goanywhere Mft Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goanywhere Mft Pro") },
        RegValue { name: "Version",     value: String::from("v1.2.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goanywhere Mft Pro") },
        RegValue { name: "Publisher",       value: String::from("Goanywhere") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goanywhere Mft Pro\\uninstall.exe\"") },
    ]
}
