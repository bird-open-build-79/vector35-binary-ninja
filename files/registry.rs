//! Windows registry read helpers for Vector35 Binary Ninja.

pub const APP_KEY: &str = "Software\\Vector35\\Vector35 Binary Ninja";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Vector35 Binary Ninja";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Vector35 Binary Ninja") },
        RegValue { name: "Version",     value: String::from("v2.0.7") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Vector35 Binary Ninja") },
        RegValue { name: "Publisher",       value: String::from("Vector35") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Vector35 Binary Ninja\\uninstall.exe\"") },
    ]
}
