//! Windows registry read helpers for Plogue Chipspeech.

pub const APP_KEY: &str = "Software\\Plogue\\Plogue Chipspeech";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plogue Chipspeech";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plogue Chipspeech") },
        RegValue { name: "Version",     value: String::from("v3.7.15") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plogue Chipspeech") },
        RegValue { name: "Publisher",       value: String::from("Plogue") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plogue Chipspeech\\uninstall.exe\"") },
    ]
}
