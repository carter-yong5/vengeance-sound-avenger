//! Windows registry read helpers for Vengeance Sound Avenger.

pub const APP_KEY: &str = "Software\\Vengeance\\Vengeance Sound Avenger";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vengeance Sound Avenger";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vengeance Sound Avenger") },
        RegValue { name: "Version",     value: String::from("v4.5.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vengeance Sound Avenger") },
        RegValue { name: "Publisher",       value: String::from("Vengeance") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vengeance Sound Avenger\\uninstall.exe\"") },
    ]
}
