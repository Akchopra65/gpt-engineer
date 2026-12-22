//! Windows registry read helpers for Gpt Engineer.

pub const APP_KEY: &str = "Software\\Gpt\\Gpt Engineer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Gpt Engineer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Gpt Engineer") },
        RegValue { name: "Version",     value: String::from("v4.6.16") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Gpt Engineer") },
        RegValue { name: "Publisher",       value: String::from("Gpt") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Gpt Engineer\\uninstall.exe\"") },
    ]
}
