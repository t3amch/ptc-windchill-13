//! Windows registry read helpers for Ptc Windchill 13.

pub const APP_KEY: &str = "Software\\Ptc\\Ptc Windchill 13";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Ptc Windchill 13";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Ptc Windchill 13") },
        RegValue { name: "Version",     value: String::from("v1.4.25") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Ptc Windchill 13") },
        RegValue { name: "Publisher",       value: String::from("Ptc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Ptc Windchill 13\\uninstall.exe\"") },
    ]
}
