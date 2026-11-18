//! Windows registry read helpers for Esko Studio 24.

pub const APP_KEY: &str = "Software\\Esko\\Esko Studio 24";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Esko Studio 24";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Esko Studio 24") },
        RegValue { name: "Version",     value: String::from("v3.3.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Esko Studio 24") },
        RegValue { name: "Publisher",       value: String::from("Esko") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Esko Studio 24\\uninstall.exe\"") },
    ]
}
