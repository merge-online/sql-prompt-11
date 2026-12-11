//! Windows registry read helpers for Sql Prompt 11.

pub const APP_KEY: &str = "Software\\Sql\\Sql Prompt 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Sql Prompt 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Sql Prompt 11") },
        RegValue { name: "Version",     value: String::from("v2.4.15") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Sql Prompt 11") },
        RegValue { name: "Publisher",       value: String::from("Sql") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Sql Prompt 11\\uninstall.exe\"") },
    ]
}
