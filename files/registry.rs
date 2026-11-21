//! Windows registry read helpers for Astrill Vpn Pro.

pub const APP_KEY: &str = "Software\\Astrill\\Astrill Vpn Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Astrill Vpn Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Astrill Vpn Pro") },
        RegValue { name: "Version",     value: String::from("v3.4.15") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Astrill Vpn Pro") },
        RegValue { name: "Publisher",       value: String::from("Astrill") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Astrill Vpn Pro\\uninstall.exe\"") },
    ]
}
