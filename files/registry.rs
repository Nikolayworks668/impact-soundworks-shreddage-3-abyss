//! Windows registry read helpers for Impact Soundworks Shreddage 3 Abyss.

pub const APP_KEY: &str = "Software\\Impact\\Impact Soundworks Shreddage 3 Abyss";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Impact Soundworks Shreddage 3 Abyss";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Impact Soundworks Shreddage 3 Abyss") },
        RegValue { name: "Version",     value: String::from("v3.9.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Impact Soundworks Shreddage 3 Abyss") },
        RegValue { name: "Publisher",       value: String::from("Impact") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Impact Soundworks Shreddage 3 Abyss\\uninstall.exe\"") },
    ]
}
