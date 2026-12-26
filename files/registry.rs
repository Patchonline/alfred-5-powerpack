//! Windows registry read helpers for Alfred 5 Powerpack.

pub const APP_KEY: &str = "Software\\Alfred\\Alfred 5 Powerpack";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Alfred 5 Powerpack";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Alfred 5 Powerpack") },
        RegValue { name: "Version",     value: String::from("v1.4.12") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Alfred 5 Powerpack") },
        RegValue { name: "Publisher",       value: String::from("Alfred") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Alfred 5 Powerpack\\uninstall.exe\"") },
    ]
}
