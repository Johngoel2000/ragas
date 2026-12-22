//! Windows registry read helpers for Ragas.

pub const APP_KEY: &str = "Software\\Ragas\\Ragas";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ragas";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ragas") },
        RegValue { name: "Version",     value: String::from("v2.4.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ragas") },
        RegValue { name: "Publisher",       value: String::from("Ragas") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ragas\\uninstall.exe\"") },
    ]
}
