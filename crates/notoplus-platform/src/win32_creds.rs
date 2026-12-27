use crate::error::{PlatformError, PlatformResult};
use crate::win32::wide;
use std::ffi::c_void;
use windows::Win32::Foundation::ERROR_NOT_FOUND;
use windows::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW,
    CredWriteW,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, PWSTR};

fn target_name(service: &str, account: &str) -> String {
    format!("{service}:{account}")
}

fn cred_free_scoped(ptr: *mut CREDENTIALW) {
    // SAFETY: `ptr` was successfully allocated by `CredReadW`.
    unsafe {
        CredFree(ptr.cast::<c_void>());
    }
}

pub(crate) fn cred_write(service: &str, account: &str, secret: &str) -> PlatformResult<()> {
    let mut target_utf16 = wide(&target_name(service, account));
    let mut user_utf16 = wide(account);
    let mut blob = secret.as_bytes().to_vec();
    let blob_len = u32::try_from(blob.len()).map_err(|err| PlatformError::Operation {
        operation: "CredWriteW",
        detail: format!("Credential payload exceeds Windows size limit: {err}"),
    })?;

    let mut cred = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_utf16.as_mut_ptr()),
        UserName: PWSTR(user_utf16.as_mut_ptr()),
        CredentialBlobSize: blob_len,
        CredentialBlob: blob.as_mut_ptr(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };

    // SAFETY: All pointers in `cred` remain valid for the duration of `CredWriteW`.
    let write_res = unsafe { CredWriteW(&raw mut cred, 0) };
    // Volatile-zero in-memory copy of the secret buffer so LLVM cannot elide the wipe.
    for byte in &mut blob {
        // SAFETY: `byte` is a valid aligned mutable reference to a `u8` element of `blob`.
        unsafe { std::ptr::write_volatile(byte, 0) };
    }
    std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);

    write_res.map_err(|err| PlatformError::Operation {
        operation: "CredWriteW",
        detail: format!("Failed saving Windows credential: {err}"),
    })
}

pub(crate) fn cred_read(service: &str, account: &str) -> PlatformResult<Option<String>> {
    let target_utf16 = wide(&target_name(service, account));
    let mut raw_ptr: *mut CREDENTIALW = std::ptr::null_mut();

    // SAFETY: `target_utf16` is NUL-terminated and `raw_ptr` receives the allocated credential.
    let read_res = unsafe {
        CredReadW(
            PCWSTR(target_utf16.as_ptr()),
            CRED_TYPE_GENERIC,
            Some(0),
            &raw mut raw_ptr,
        )
    };

    if let Err(err) = read_res {
        if err.code() == ERROR_NOT_FOUND.to_hresult() {
            return Ok(None);
        }
        return Err(PlatformError::Operation {
            operation: "CredReadW",
            detail: format!("Failed reading Windows credential: {err}"),
        });
    }

    if raw_ptr.is_null() {
        return Ok(None);
    }

    // SAFETY: `raw_ptr` is non-null after successful `CredReadW` and valid until `CredFree`.
    let cred_ref = unsafe { &*raw_ptr };
    let (blob_ptr, blob_len) = (cred_ref.CredentialBlob, cred_ref.CredentialBlobSize);
    let secret = if blob_ptr.is_null() || blob_len == 0 {
        Some(String::new())
    } else {
        let len = usize::try_from(blob_len).unwrap_or(0);
        // SAFETY: `blob_ptr` points to `len` valid bytes owned by `raw_ptr` until `CredFree`.
        let slice = unsafe { std::slice::from_raw_parts(blob_ptr, len) };
        std::str::from_utf8(slice).ok().map(ToString::to_string)
    };

    cred_free_scoped(raw_ptr);

    secret.map_or_else(
        || {
            Err(PlatformError::Operation {
                operation: "CredReadW",
                detail: "Stored credential bytes are not valid UTF-8".to_string(),
            })
        },
        |val| Ok(Some(val)),
    )
}

pub(crate) fn cred_delete(service: &str, account: &str) -> PlatformResult<()> {
    let target_utf16 = wide(&target_name(service, account));
    // SAFETY: `target_utf16` is a valid NUL-terminated UTF-16 target name.
    let del_res = unsafe { CredDeleteW(PCWSTR(target_utf16.as_ptr()), CRED_TYPE_GENERIC, Some(0)) };
    match del_res {
        Ok(()) => Ok(()),
        Err(err) if err.code() == ERROR_NOT_FOUND.to_hresult() => Ok(()),
        Err(err) => Err(PlatformError::Operation {
            operation: "CredDeleteW",
            detail: format!("Failed deleting Windows credential: {err}"),
        }),
    }
}

pub(crate) fn shell_open_url(url: &str) -> PlatformResult<()> {
    shell_open_target(url, "ShellExecuteW(url)")
}

pub(crate) fn shell_open_path(path: &std::path::Path) -> PlatformResult<()> {
    let target = path.to_string_lossy();
    shell_open_target(&target, "ShellExecuteW(path)")
}

fn shell_open_target(target: &str, operation: &'static str) -> PlatformResult<()> {
    let target_utf16 = wide(target);
    let verb_utf16 = wide("open");
    // SAFETY: Opening a validated URL or vault attachment path via the default Windows shell handler.
    let hinst = unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb_utf16.as_ptr()),
            PCWSTR(target_utf16.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if (hinst.0 as isize) <= 32 {
        return Err(PlatformError::Operation {
            operation,
            detail: format!(
                "Windows shell failed opening target (code {})",
                hinst.0 as isize
            ),
        });
    }
    Ok(())
}
