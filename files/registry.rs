//! Windows registry read helpers for Audiothing Wall Of Sound.

pub const APP_KEY: &str = "Software\\Audiothing\\Audiothing Wall Of Sound";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Audiothing Wall Of Sound";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Audiothing Wall Of Sound") },
        RegValue { name: "Version",     value: String::from("v4.6.0") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Audiothing Wall Of Sound") },
        RegValue { name: "Publisher",       value: String::from("Audiothing") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Audiothing Wall Of Sound\\uninstall.exe\"") },
    ]
}
