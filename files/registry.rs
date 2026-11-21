//! Windows registry read helpers for Ease Us Mobimover Pro 6.

pub const APP_KEY: &str = "Software\\Ease\\Ease Us Mobimover Pro 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ease Us Mobimover Pro 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ease Us Mobimover Pro 6") },
        RegValue { name: "Version",     value: String::from("v4.0.21") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ease Us Mobimover Pro 6") },
        RegValue { name: "Publisher",       value: String::from("Ease") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ease Us Mobimover Pro 6\\uninstall.exe\"") },
    ]
}
