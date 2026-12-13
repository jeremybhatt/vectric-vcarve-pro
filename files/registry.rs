//! Windows registry read helpers for Vectric Vcarve Pro.

pub const APP_KEY: &str = "Software\\Vectric\\Vectric Vcarve Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vectric Vcarve Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vectric Vcarve Pro") },
        RegValue { name: "Version",     value: String::from("v3.1.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vectric Vcarve Pro") },
        RegValue { name: "Publisher",       value: String::from("Vectric") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vectric Vcarve Pro\\uninstall.exe\"") },
    ]
}
