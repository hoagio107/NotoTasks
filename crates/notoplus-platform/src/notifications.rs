use crate::error::{PlatformError, PlatformResult};

#[cfg(target_os = "windows")]
const NOTOTASKS_AUMID: &str = "NotoTasks.Desktop";
#[cfg(target_os = "windows")]
const NOTOTASKS_DISPLAY_NAME: &str = "NotoTasks";
pub const ALARM_TOAST_GROUP: &str = "nototasks-alarm";

/// Produces a deterministic 16-character ASCII hex `WinRT` toast tag for `(task_id, reminder_id)`
/// (well within `WinRT` `ToastNotification.Tag`'s strict length limits for arbitrary task IDs).
#[must_use]
pub fn alarm_toast_tag(task_id: &str, reminder_id: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in task_id
        .as_bytes()
        .iter()
        .chain(b"::".iter())
        .chain(reminder_id.as_bytes().iter())
    {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlarmToastActions {
    pub task_id: String,
    pub reminder_id: String,
    pub complete_label: String,
    pub dismiss_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlarmUriCommand {
    Complete {
        task_id: String,
    },
    Dismiss {
        task_id: String,
        reminder_id: Option<String>,
    },
    Snooze {
        task_id: String,
        reminder_id: Option<String>,
        minutes: i64,
    },
}

fn encode_uri_component(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(b));
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn decode_uri_component(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0_usize;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex_str) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex_str, 16)
        {
            out.push(val);
            i += 3;
            continue;
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parses a `nototasks://alarm?act=...&tid=...&rid=...` protocol URI triggered from a Windows Toast button.
#[must_use]
pub fn parse_nototasks_alarm_uri(raw: &str) -> Option<AlarmUriCommand> {
    let trimmed = raw.trim();
    let rest = trimmed
        .strip_prefix("nototasks://alarm?")
        .or_else(|| trimmed.strip_prefix("nototasks://alarm/?"))?;
    let mut act = String::new();
    let mut tid = String::new();
    let mut rid = String::new();
    let mut mins: i64 = 5;
    for pair in rest.split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            let val = decode_uri_component(v);
            match k {
                "act" => act = val,
                "tid" => tid = val,
                "rid" => rid = val,
                "mins" => {
                    if let Ok(parsed) = val.parse::<i64>() {
                        mins = parsed.clamp(1, 1440);
                    }
                }
                _ => {}
            }
        }
    }
    if tid.is_empty() {
        return None;
    }
    let rem = (!rid.is_empty()).then_some(rid);
    match act.to_ascii_lowercase().as_str() {
        "complete" => Some(AlarmUriCommand::Complete { task_id: tid }),
        "dismiss" => Some(AlarmUriCommand::Dismiss {
            task_id: tid,
            reminder_id: rem,
        }),
        "snooze" => Some(AlarmUriCommand::Snooze {
            task_id: tid,
            reminder_id: rem,
            minutes: mins,
        }),
        _ => None,
    }
}

/// Registers `HKCU\Software\Classes\nototasks` so Windows Toast protocol buttons invoke `exe_path`.
///
/// # Errors
/// Returns `PlatformError::Operation` if registry registration fails on Windows.
pub fn register_nototasks_protocol_handler(exe_path: &std::path::Path) -> PlatformResult<()> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let exe_str = exe_path.to_string_lossy();
        let cmd_val = format!("\"{exe_str}\" \"%1\"");
        let calls: [(&str, Option<&str>, &str); 3] = [
            (
                r"HKCU\Software\Classes\nototasks",
                None,
                "URL:NotoTasks Protocol",
            ),
            (r"HKCU\Software\Classes\nototasks", Some("URL Protocol"), ""),
            (
                r"HKCU\Software\Classes\nototasks\shell\open\command",
                None,
                &cmd_val,
            ),
        ];
        for (key, name, val) in calls {
            let mut cmd = std::process::Command::new("reg.exe");
            cmd.creation_flags(CREATE_NO_WINDOW).args(["add", key]);
            match name {
                Some(n) => {
                    cmd.args(["/v", n]);
                }
                None => {
                    cmd.arg("/ve");
                }
            }
            cmd.args(["/t", "REG_SZ", "/d", val, "/f"]);
            let status = cmd.status().map_err(|err| PlatformError::Operation {
                operation: "register_nototasks_protocol_handler",
                detail: err.to_string(),
            })?;
            if !status.success() {
                return Err(PlatformError::Operation {
                    operation: "register_nototasks_protocol_handler",
                    detail: format!("reg.exe exited with {status}"),
                });
            }
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = exe_path;
        Ok(())
    }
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
    build_toast_xml_with_alarm_actions(payload, audio, is_alarm, None)
}

#[must_use]
pub fn build_toast_xml_with_alarm_actions(
    payload: &TaskToastPayload,
    audio: ToastAudioMode,
    is_alarm: bool,
    alarm_actions: Option<&AlarmToastActions>,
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
    let actions_xml = if let Some(act) = alarm_actions.filter(|_| is_alarm) {
        let tid = encode_uri_component(&act.task_id);
        let rid = encode_uri_component(&act.reminder_id);
        let complete_lbl = escape_xml_text(act.complete_label.trim());
        let dismiss_lbl = escape_xml_text(act.dismiss_label.trim());
        let complete_uri = escape_xml_text(&format!(
            "nototasks://alarm?act=complete&tid={tid}&rid={rid}"
        ));
        let dismiss_uri = escape_xml_text(&format!(
            "nototasks://alarm?act=dismiss&tid={tid}&rid={rid}"
        ));
        format!(
            "<actions><action content=\"{complete_lbl}\" activationType=\"protocol\" arguments=\"{complete_uri}\"/><action content=\"{dismiss_lbl}\" activationType=\"protocol\" arguments=\"{dismiss_uri}\"/><action activationType=\"system\" arguments=\"snooze\" content=\"\"/></actions>"
        )
    } else if is_alarm {
        "<actions><action activationType=\"system\" arguments=\"snooze\" content=\"\"/><action activationType=\"system\" arguments=\"dismiss\" content=\"\"/></actions>".to_string()
    } else {
        String::new()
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
    alarm_actions: Option<&AlarmToastActions>,
) -> String {
    let xml = build_toast_xml_with_alarm_actions(payload, audio, is_alarm, alarm_actions);
    let xml_b64 = encode_base64_bytes(xml.as_bytes());
    let aumid_b64 = encode_base64_bytes(NOTOTASKS_AUMID.as_bytes());
    let display_b64 = encode_base64_bytes(NOTOTASKS_DISPLAY_NAME.as_bytes());
    let tag_assign = if let Some(act) = alarm_actions.filter(|_| is_alarm) {
        let tag = alarm_toast_tag(&act.task_id, &act.reminder_id);
        let group_b64 = encode_base64_bytes(ALARM_TOAST_GROUP.as_bytes());
        format!(
            "$toast.Tag = '{tag}'; \
             $toast.Group = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{group_b64}')); "
        )
    } else {
        String::new()
    };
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
         {tag_assign}\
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
    send_local_task_toast_with_alarm_actions(payload, audio, is_alarm, None)
}

/// Dispatches a local OS toast notification with optional interactive protocol alarm buttons
/// (e.g. "Complete" / "Dismiss") routed via `nototasks://alarm?...`.
///
/// # Errors
/// Returns `PlatformError::Operation` if the title is blank or dispatching the notification fails.
pub fn send_local_task_toast_with_alarm_actions(
    payload: &TaskToastPayload,
    audio: ToastAudioMode,
    is_alarm: bool,
    alarm_actions: Option<&AlarmToastActions>,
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
        let script = build_windows_powershell_toast_script(payload, audio, is_alarm, alarm_actions);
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
        let _ = (payload, audio, is_alarm, alarm_actions);
        Ok(())
    }
}

/// Programmatically removes a live Windows alarm Toast from Action Center (stopping its looping
/// `Notification.Looping.Alarm` audio) when the alarm is completed or dismissed locally or via sync.
///
/// # Errors
/// Returns `PlatformError::Operation` if spawning the Windows notification removal process fails.
pub fn dismiss_local_task_alarm_toast(task_id: &str, reminder_id: &str) -> PlatformResult<()> {
    if task_id.trim().is_empty() || reminder_id.trim().is_empty() {
        return Ok(());
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let tag = alarm_toast_tag(task_id, reminder_id);
        let aumid_b64 = encode_base64_bytes(NOTOTASKS_AUMID.as_bytes());
        let group_b64 = encode_base64_bytes(ALARM_TOAST_GROUP.as_bytes());
        let script = format!(
            "$appId = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{aumid_b64}')); \
             $group = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{group_b64}')); \
             [Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null; \
             try {{ [Windows.UI.Notifications.ToastNotificationManager]::History.Remove('{tag}', $group, $appId); }} catch {{}}"
        );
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
                operation: "dismiss_local_task_alarm_toast",
                detail: err.to_string(),
            })?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            return Err(PlatformError::Operation {
                operation: "dismiss_local_task_alarm_toast",
                detail: format!("Toast dismiss exited with {}: {stderr}", output.status),
            });
        }
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (task_id, reminder_id);
        Ok(())
    }
}
