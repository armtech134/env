fn contains_entry(current: &str, value: &str) -> bool {
    !current.is_empty() && current.split(';').any(|entry| entry == value)
}

#[cfg(windows)]
mod platform {
    use std::fmt;
    use windows_registry::{CURRENT_USER, Key, Type};
    use windows_result::HRESULT;
    use windows_sys::Win32::Foundation::{LPARAM, WPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
    };

    const ENVIRONMENT_KEY: &str = "Environment";
    const ERROR_FILE_NOT_FOUND: i32 = 2;

    pub type Result<T> = std::result::Result<T, StoreError>;

    #[derive(Debug)]
    pub struct StoreError {
        message: String,
        missing: bool,
    }

    impl StoreError {
        fn windows(message: impl Into<String>) -> Self {
            Self {
                message: message.into(),
                missing: false,
            }
        }

        fn missing(name: &str) -> Self {
            Self {
                message: format!("environment variable {name:?} does not exist"),
                missing: true,
            }
        }

        fn existing(name: &str) -> Self {
            Self {
                message: format!("environment variable {name:?} already exists"),
                missing: false,
            }
        }

        fn duplicate(name: &str, value: &str) -> Self {
            Self {
                message: format!("value {value:?} already exists in environment variable {name:?}"),
                missing: false,
            }
        }
    }

    impl fmt::Display for StoreError {
        fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str(&self.message)
        }
    }

    impl std::error::Error for StoreError {}

    fn open() -> Result<Key> {
        CURRENT_USER
            .create(ENVIRONMENT_KEY)
            .map_err(|error| StoreError::windows(error.to_string()))
    }

    fn is_missing(error: &windows_result::Error) -> bool {
        error.code() == HRESULT::from_components(1, 7, ERROR_FILE_NOT_FOUND as u32)
    }

    fn get_raw(name: &str) -> Result<(String, Type)> {
        let key = open()?;
        let value_type = key.get_type(name).map_err(|error| {
            if is_missing(&error) {
                StoreError::missing(name)
            } else {
                StoreError::windows(error.to_string())
            }
        })?;
        let value = key
            .get_string(name)
            .map_err(|error| StoreError::windows(error.to_string()))?;
        Ok((value, value_type))
    }

    fn set(name: &str, value: &str, value_type: Type) -> Result<()> {
        let key = open()?;
        if value_type == Type::ExpandString {
            key.set_expand_string(name, value)
        } else {
            key.set_string(name, value)
        }
        .map_err(|error| StoreError::windows(error.to_string()))?;
        notify_environment_changed();
        Ok(())
    }

    pub fn get(name: &str) -> Result<String> {
        Ok(get_raw(name)?.0)
    }

    pub fn create(name: &str, value: &str) -> Result<()> {
        match get_raw(name) {
            Ok(_) => Err(StoreError::existing(name)),
            Err(error) if error.missing => set(name, value, Type::String),
            Err(error) => Err(error),
        }
    }

    pub fn update(name: &str, value: &str) -> Result<()> {
        let (_, value_type) = get_raw(name)?;
        set(name, value, value_type)
    }

    pub fn append(name: &str, value: &str) -> Result<()> {
        let (current, value_type) = get_raw(name)?;
        if super::contains_entry(&current, value) {
            return Err(StoreError::duplicate(name, value));
        }
        let updated = if current.is_empty() {
            value.to_owned()
        } else {
            format!("{};{}", current.trim_end_matches(';'), value)
        };
        set(name, &updated, value_type)
    }

    pub fn remove(name: &str) -> Result<()> {
        let key = open()?;
        key.remove_value(name).map_err(|error| {
            if is_missing(&error) {
                StoreError::missing(name)
            } else {
                StoreError::windows(error.to_string())
            }
        })?;
        notify_environment_changed();
        Ok(())
    }

    fn notify_environment_changed() {
        unsafe {
            let environment = "Environment\0".encode_utf16().collect::<Vec<_>>();
            let mut result: usize = 0;
            SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                0 as WPARAM,
                environment.as_ptr() as LPARAM,
                SMTO_ABORTIFHUNG,
                5000,
                &mut result as *mut usize as *mut usize,
            );
        }
    }
}

#[cfg(not(windows))]
mod platform {
    #[derive(Debug)]
    pub struct StoreError;

    impl std::fmt::Display for StoreError {
        fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            formatter.write_str(
                "persistent environment variable management is currently supported only on Windows",
            )
        }
    }

    impl std::error::Error for StoreError {}
    pub type Result<T> = std::result::Result<T, StoreError>;

    pub fn get(_: &str) -> Result<String> {
        Err(StoreError)
    }
    pub fn create(_: &str, _: &str) -> Result<()> {
        Err(StoreError)
    }
    pub fn update(_: &str, _: &str) -> Result<()> {
        Err(StoreError)
    }
    pub fn append(_: &str, _: &str) -> Result<()> {
        Err(StoreError)
    }
    pub fn remove(_: &str) -> Result<()> {
        Err(StoreError)
    }
}

pub use platform::*;

#[cfg(test)]
mod tests {
    use super::contains_entry;

    #[test]
    fn detects_exact_semicolon_separated_entries() {
        assert!(contains_entry(
            "C:\\Tools;C:\\Flutter\\bin",
            "C:\\Flutter\\bin"
        ));
        assert!(contains_entry(
            "C:\\Tools;C:\\Flutter\\bin;",
            "C:\\Flutter\\bin"
        ));
    }

    #[test]
    fn does_not_match_substrings_or_partial_entries() {
        assert!(!contains_entry(
            "C:\\Flutter\\bin-extra",
            "C:\\Flutter\\bin"
        ));
        assert!(!contains_entry(
            "C:\\Tools;C:\\Flutter\\bin-extra",
            "C:\\Flutter\\bin"
        ));
    }

    #[test]
    fn empty_value_is_not_present_in_an_empty_variable() {
        assert!(!contains_entry("", ""));
    }
}
