//! Windows registry read helpers for Waves Nx Virtual Mix Room.

pub const APP_KEY: &str = "Software\\Waves\\Waves Nx Virtual Mix Room";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Waves Nx Virtual Mix Room";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Waves Nx Virtual Mix Room") },
        RegValue { name: "Version",     value: String::from("v4.4.0") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Waves Nx Virtual Mix Room") },
        RegValue { name: "Publisher",       value: String::from("Waves") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Waves Nx Virtual Mix Room\\uninstall.exe\"") },
    ]
}
