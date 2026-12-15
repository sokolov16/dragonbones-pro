//! Windows registry read helpers for Dragonbones Pro.

pub const APP_KEY: &str = "Software\\Dragonbones\\Dragonbones Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Dragonbones Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Dragonbones Pro") },
        RegValue { name: "Version",     value: String::from("v1.8.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Dragonbones Pro") },
        RegValue { name: "Publisher",       value: String::from("Dragonbones") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Dragonbones Pro\\uninstall.exe\"") },
    ]
}
