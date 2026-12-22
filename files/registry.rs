//! Windows registry read helpers for Image Line Fruity Love Philter.

pub const APP_KEY: &str = "Software\\Image\\Image Line Fruity Love Philter";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Image Line Fruity Love Philter";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Image Line Fruity Love Philter") },
        RegValue { name: "Version",     value: String::from("v4.7.23") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Image Line Fruity Love Philter") },
        RegValue { name: "Publisher",       value: String::from("Image") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Image Line Fruity Love Philter\\uninstall.exe\"") },
    ]
}
