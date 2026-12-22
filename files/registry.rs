//! Windows registry read helpers for Plugin Alliance Vertigo Vsc 2.

pub const APP_KEY: &str = "Software\\Plugin\\Plugin Alliance Vertigo Vsc 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plugin Alliance Vertigo Vsc 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plugin Alliance Vertigo Vsc 2") },
        RegValue { name: "Version",     value: String::from("v1.6.17") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plugin Alliance Vertigo Vsc 2") },
        RegValue { name: "Publisher",       value: String::from("Plugin") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plugin Alliance Vertigo Vsc 2\\uninstall.exe\"") },
    ]
}
