//! Windows registry read helpers for Netdata.

pub const APP_KEY: &str = "Software\\Netdata\\Netdata";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Netdata";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Netdata") },
        RegValue { name: "Version",     value: String::from("v3.6.28") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Netdata") },
        RegValue { name: "Publisher",       value: String::from("Netdata") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Netdata\\uninstall.exe\"") },
    ]
}
