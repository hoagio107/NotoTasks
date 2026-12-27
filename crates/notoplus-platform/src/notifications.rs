use crate::error::{PlatformError, PlatformResult};

#[cfg(target_os = "windows")]
const NOTOTASKS_AUMID: &str = "NotoTasks.Desktop";
#[cfg(target_os = "windows")]
const NOTOTASKS_DISPLAY_NAME: &str = "NotoTasks";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToastAudioMode {
    Silent,
    #[default]
    Chime,
    Pop,
    Subtle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskToastPayload {
    pub title: String,
    pub body: String,
    pub attribution: String,
}

#[must_use]
pub fn escape_xml_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

#[must_use]
pub fn build_toast_xml(payload: &TaskToastPayload) -> String {
    build_toast_xml_with_alarm(payload, ToastAudioMode::Chime, false)
}

#[must_use]
pub fn build_toast_xml_with_options(payload: &TaskToastPayload, silent: bool) -> String {
    let audio = if silent {
        ToastAudioMode::Silent
    } else {
        ToastAudioMode::Chime
    };
    build_toast_xml_with_alarm(payload, audio, false)
}

#[must_use]
pub fn build_toast_xml_with_audio(payload: &TaskToastPayload, audio: ToastAudioMode) -> String {
    build_toast_xml_with_alarm(payload, audio, false)
}

#[must_use]
pub fn build_toast_xml_with_alarm(
    payload: &TaskToastPayload,
    audio: ToastAudioMode,
    is_alarm: bool,
) -> String {
    let title = escape_xml_text(payload.title.trim());
    let body = escape_xml_text(payload.body.trim());
    let attr = escape_xml_text(payload.attribution.trim());
    let attr_xml = if attr.is_empty() {
        String::new()
    } else {
        format!("<text placement=\"attribution\">{attr}</text>")
    };
    let toast_open = if is_alarm {
        "<toast scenario=\"alarm\">"
    } else {
        "<toast>"
    };
    let actions_xml = if is_alarm {
        "<actions><action activationType=\"system\" arguments=\"snooze\" content=\"\"/><action activationType=\"system\" arguments=\"dismiss\" content=\"\"/></actions>"
    } else {
        ""
    };
    let audio_xml = match audio {
        ToastAudioMode::Silent => "<audio silent=\"true\"/>",
        _ if is_alarm => {
            "<audio src=\"ms-winsoundevent:Notification.Looping.Alarm\" loop=\"true\"/>"
        }
        ToastAudioMode::Chime => "<audio src=\"ms-winsoundevent:Notification.Reminder\"/>",
        ToastAudioMode::Pop => "<audio src=\"ms-winsoundevent:Notification.IM\"/>",
        ToastAudioMode::Subtle => "<audio src=\"ms-winsoundevent:Notification.Default\"/>",
    };
    format!(
        "{toast_open}<visual><binding template=\"ToastGeneric\"><text>{title}</text><text>{body}</text>{attr_xml}</binding></visual>{actions_xml}{audio_xml}</toast>"
    )
}

#[cfg(target_os = "windows")]
fn encode_base64_bytes(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        let triple = (u32::from(b0) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        out.push(char::from(TABLE[((triple >> 18) & 0x3F) as usize]));
        out.push(char::from(TABLE[((triple >> 12) & 0x3F) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[((triple >> 6) & 0x3F) as usize]));
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[(triple & 0x3F) as usize]));
        } else {
            out.push('=');
        }
    }
    out
}

#[cfg(target_os = "windows")]
fn build_windows_powershell_toast_script(
    payload: &TaskToastPayload,
    audio: ToastAudioMode,
    is_alarm: bool,
) -> String {
    let xml = build_toast_xml_with_alarm(payload, audio, is_alarm);
    let xml_b64 = encode_base64_bytes(xml.as_bytes());
    let aumid_b64 = encode_base64_bytes(NOTOTASKS_AUMID.as_bytes());
    let display_b64 = encode_base64_bytes(NOTOTASKS_DISPLAY_NAME.as_bytes());
    format!(
        "$appId = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{aumid_b64}')); \
         $displayName = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{display_b64}')); \
         $regPath = 'HKCU:\\Software\\Classes\\AppUserModelId\\' + $appId; \
         New-Item -Path $regPath -Force | Out-Null; \
         New-ItemProperty -Path $regPath -Name 'DisplayName' -Value $displayName -PropertyType String -Force | Out-Null; \
         [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
         [Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null; \
         $xmlText = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{xml_b64}')); \
         $doc = New-Object Windows.Data.Xml.Dom.XmlDocument; \
         $doc.LoadXml($xmlText); \
         $toast = [Windows.UI.Notifications.ToastNotification]::new($doc); \
         [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier($appId).Show($toast);"
    )
}

#[cfg(target_os = "windows")]
fn encode_utf16_le_base64(script: &str) -> String {
    let mut bytes = Vec::with_capacity(script.len() * 2);
    for unit in script.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    encode_base64_bytes(&bytes)
}

/// Dispatches a local OS toast notification for a scheduled task reminder.
///
/// # Errors
/// Returns `PlatformError::Operation` if the title is blank or dispatching the notification fails.
pub fn send_local_task_toast(payload: &TaskToastPayload) -> PlatformResult<()> {
    send_local_task_toast_with_options(payload, false)
}

/// Dispatches a local OS toast notification with explicit sound suppression control.
///
/// # Errors
/// Returns `PlatformError::Operation` if the title is blank or dispatching the notification fails.
pub fn send_local_task_toast_with_options(
    payload: &TaskToastPayload,
    silent: bool,
) -> PlatformResult<()> {
    let audio = if silent {
        ToastAudioMode::Silent
    } else {
        ToastAudioMode::Chime
    };
    send_local_task_toast_with_alarm(payload, audio, false)
}

/// Dispatches a local OS toast notification with explicit audio mode selection.
///
/// # Errors
/// Returns `PlatformError::Operation` if the title is blank or dispatching the notification fails.
pub fn send_local_task_toast_with_audio(
    payload: &TaskToastPayload,
    audio: ToastAudioMode,
) -> PlatformResult<()> {
    send_local_task_toast_with_alarm(payload, audio, false)
}

/// Dispatches a local OS toast notification with explicit audio mode and alarm scenario support.
///
/// # Errors
/// Returns `PlatformError::Operation` if the title is blank or dispatching the notification fails.
pub fn send_local_task_toast_with_alarm(
    payload: &TaskToastPayload,
    audio: ToastAudioMode,
    is_alarm: bool,
) -> PlatformResult<()> {
    if payload.title.trim().is_empty() {
        return Err(PlatformError::Operation {
            operation: "send_local_task_toast",
            detail: "Toast title cannot be empty".to_string(),
        });
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let script = build_windows_powershell_toast_script(payload, audio, is_alarm);
        let encoded = encode_utf16_le_base64(&script);
        let output = std::process::Command::new("powershell.exe")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-EncodedCommand",
                &encoded,
            ])
            .output()
            .map_err(|err| PlatformError::Operation {
                operation: "send_local_task_toast",
                detail: err.to_string(),
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let detail = if !stderr.is_empty() {
                format!("Toast dispatcher exited with {}: {stderr}", output.status)
            } else if !stdout.is_empty() {
                format!("Toast dispatcher exited with {}: {stdout}", output.status)
            } else {
                format!("Toast dispatcher exited with status {}", output.status)
            };
            return Err(PlatformError::Operation {
                operation: "send_local_task_toast",
                detail,
            });
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (payload, audio, is_alarm);
        Ok(())
    }
}
