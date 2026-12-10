#![no_std]
#![warn(missing_docs)]

//! # is_wine
//!
//! A library to easily check if the current app is running under wine.
//!
//! ```
//! use is_wine::{is_wine, is_wine_lax, try_is_wine, wine_version, wine_version_str};
//!
//! let under_wine = is_wine();      // bool, panics on failure
//! let lax = is_wine_lax();         // bool, never panics
//! let result = try_is_wine();      // Result<bool, IsWineError>
//! let version = wine_version();    // Option<&'static CStr>, None off wine
//! let version = wine_version_str();// Option<&'static str>, None off wine
//! # let _ = (under_wine, lax, result, version);
//! ```

mod error {
    use core::fmt;

    /// An error raised by is_wine.
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[non_exhaustive]
    pub struct IsWineError {
        module: &'static str,
        code: u32,
    }

    impl IsWineError {
        #[cfg(any(windows, test))]
        pub(crate) fn new(module: &'static str, code: u32) -> Self {
            Self { module, code }
        }

        /// The module whose lookup failed.
        pub fn module(&self) -> &'static str {
            self.module
        }

        /// The win32 error code reported by the failing call.
        pub fn win32_code(&self) -> u32 {
            self.code
        }
    }

    impl fmt::Display for IsWineError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(
                f,
                "failed to check wine runtime: module '{}' (win32 error {})",
                self.module, self.code
            )
        }
    }

    impl core::error::Error for IsWineError {}

    /// The is_wine type-safe result type.
    pub type IsWineResult<T> = Result<T, IsWineError>;
}

#[cfg(windows)]
mod platform {
    use core::ffi::{c_char, CStr};

    use crate::{error::IsWineResult, IsWineError};

    type ModuleHandle = *mut core::ffi::c_void;
    type Pcstr = *const c_char;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        unsafe fn GetModuleHandleA(lpname: Pcstr) -> ModuleHandle;
        unsafe fn GetProcAddress(
            hmodule: ModuleHandle,
            lpprocname: Pcstr,
        ) -> *mut core::ffi::c_void;
        unsafe fn GetLastError() -> u32;
    }

    const NTDLL_MODULE_NAME: &str = "ntdll.dll";
    const NTDLL_MODULE: Pcstr = c"ntdll.dll".as_ptr();
    const WINE_DETECTION_PROC: Pcstr = c"wine_get_version".as_ptr();

    /// Check if app is running under wine. Panics on failure.
    pub fn is_wine() -> bool {
        try_is_wine().unwrap()
    }

    /// Check if app is running under wine. Returns an error on failure.
    pub fn try_is_wine() -> IsWineResult<bool> {
        let module_handle = unsafe { GetModuleHandleA(NTDLL_MODULE) };

        // If ntdll module could not be found we return an error.
        // NOTE: This should never happen normally but if it does we have a sane default.
        if module_handle.is_null() {
            let code = unsafe { GetLastError() };
            let error = IsWineError::new(NTDLL_MODULE_NAME, code);
            return Err(error);
        }

        let address = unsafe { GetProcAddress(module_handle, WINE_DETECTION_PROC) };
        Ok(!address.is_null())
    }

    /// Check if app is running under wine. Returns false on failure.
    pub fn is_wine_lax() -> bool {
        try_is_wine().unwrap_or(false)
    }

    /// Returns the wine version string (e.g. `wine-10.0`) when running under
    /// wine, `None` otherwise. Never panics.
    pub fn wine_version() -> Option<&'static CStr> {
        let module_handle = unsafe { GetModuleHandleA(NTDLL_MODULE) };
        if module_handle.is_null() {
            return None;
        }

        let address = unsafe { GetProcAddress(module_handle, WINE_DETECTION_PROC) };
        if address.is_null() {
            return None;
        }

        // Convert ProcAddress void ptr to a typed callable function.
        let wine_get_version: unsafe extern "C" fn() -> *const c_char =
            unsafe { core::mem::transmute(address) };

        let version = unsafe { wine_get_version() };
        if version.is_null() {
            return None;
        }

        let output = unsafe { CStr::from_ptr(version) };
        Some(output)
    }

    /// Returns the wine version as a UTF-8 string slice (e.g. `wine-10.0`)
    /// when running under wine, `None` otherwise or when the reported version
    /// is not valid UTF-8. Never panics.
    pub fn wine_version_str() -> Option<&'static str> {
        wine_version().and_then(|version| version.to_str().ok())
    }
}

// Applications not running under windows cannot be running under wine
#[cfg(not(windows))]
mod platform {
    use core::ffi::CStr;

    use crate::error::IsWineResult;

    /// Check if app is running under wine. This is always false off Windows.
    pub fn is_wine() -> bool {
        false
    }

    /// Check if app is running under wine. This is always `Ok(false)` off Windows.
    pub fn try_is_wine() -> IsWineResult<bool> {
        Ok(false)
    }

    /// Check if app is running under wine. This is always false off Windows.
    pub fn is_wine_lax() -> bool {
        false
    }

    /// Returns the wine version string. This is always `None` off Windows.
    pub fn wine_version() -> Option<&'static CStr> {
        None
    }

    /// Returns the wine version string. This is always `None` off Windows.
    pub fn wine_version_str() -> Option<&'static str> {
        None
    }
}

pub use error::*;
pub use platform::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_result_is_consistent() {
        let detected = try_is_wine();
        assert!(detected.is_ok());
        assert_eq!(detected.unwrap(), is_wine());
        assert_eq!(is_wine_lax(), is_wine());
        assert_eq!(wine_version().is_some(), is_wine());
        assert_eq!(
            wine_version_str(),
            wine_version().and_then(|v| v.to_str().ok())
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_is_never_wine() {
        assert!(!is_wine());
        assert!(!is_wine_lax());
        assert_eq!(try_is_wine(), Ok(false));
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_has_no_wine_version() {
        assert!(wine_version().is_none());
        assert!(wine_version_str().is_none());
    }

    #[test]
    fn error_carries_context() {
        let error = IsWineError::new("ntdll.dll", 126);
        assert_eq!(error.module(), "ntdll.dll");
        assert_eq!(error.win32_code(), 126);
    }

    #[test]
    fn error_is_a_core_error() {
        fn assert_error<T: core::error::Error>() {}
        assert_error::<IsWineError>();
    }
}
