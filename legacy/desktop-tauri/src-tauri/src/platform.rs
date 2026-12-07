#[cfg(target_os = "windows")]
pub(crate) fn wide(value: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(value)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

#[cfg(target_os = "windows")]
pub(crate) fn ensure_windows_aumid_registered(app_id: &str, display_name: &str) {
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, REG_SZ, RegCloseKey, RegCreateKeyW, RegSetValueExW,
    };
    use windows::core::PCWSTR;

    let subkey = wide(&format!("Software\\Classes\\AppUserModelId\\{app_id}"));
    let value_name = wide("DisplayName");
    let value_data = wide(display_name);
    let mut value_bytes = Vec::with_capacity(value_data.len() * 2);
    for unit in value_data {
        value_bytes.extend_from_slice(&unit.to_le_bytes());
    }

    let mut hkey = HKEY::default();
    // SAFETY: `subkey` is a valid NUL-terminated UTF-16 buffer and `hkey` is stack-allocated.
    let create_res =
        unsafe { RegCreateKeyW(HKEY_CURRENT_USER, PCWSTR(subkey.as_ptr()), &raw mut hkey) };
    if create_res.is_ok() {
        // SAFETY: `hkey` was opened by `RegCreateKeyW`, `value_name` is NUL-terminated UTF-16, and `value_bytes` outlives the call.
        let _ = unsafe {
            RegSetValueExW(
                hkey,
                PCWSTR(value_name.as_ptr()),
                Some(0),
                REG_SZ,
                Some(&value_bytes),
            )
        };
        // SAFETY: `hkey` is a valid handle returned by `RegCreateKeyW` and is closed once.
        let _ = unsafe { RegCloseKey(hkey) };
    }
}
