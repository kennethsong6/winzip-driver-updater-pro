//! Windows registry read helpers for Winzip Driver Updater Pro.

pub const APP_KEY: &str = "Software\\Winzip\\Winzip Driver Updater Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Winzip Driver Updater Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Winzip Driver Updater Pro") },
        RegValue { name: "Version",     value: String::from("v4.6.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Winzip Driver Updater Pro") },
        RegValue { name: "Publisher",       value: String::from("Winzip") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Winzip Driver Updater Pro\\uninstall.exe\"") },
    ]
}
