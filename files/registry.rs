//! Windows registry read helpers for Softube Chandler Germanium Compressor.

pub const APP_KEY: &str = "Software\\Softube\\Softube Chandler Germanium Compressor";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Chandler Germanium Compressor";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Chandler Germanium Compressor") },
        RegValue { name: "Version",     value: String::from("v4.4.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Chandler Germanium Compressor") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Chandler Germanium Compressor\\uninstall.exe\"") },
    ]
}
