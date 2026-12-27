use crate::{
    TaskToastPayload, ToastAudioMode, build_toast_xml, build_toast_xml_with_alarm,
    build_toast_xml_with_audio, open_external_url, open_vault_attachment,
    resolve_safe_vault_attachment, send_local_task_toast,
};

#[test]
fn open_external_url_rejects_non_http_schemes() {
    for bad in [
        "",
        "   ",
        "file:///C:/Windows/calc.exe",
        "javascript:alert(1)",
        "ms-msdt:/id",
    ] {
        let err = open_external_url(bad);
        assert!(err.is_err(), "Expected rejection for unsafe URL: {bad}");
    }
}

#[test]
fn task_toast_xml_escapes_special_chars_and_rejects_empty_title() {
    let payload = TaskToastPayload {
        title: "Review <PR> & \"sync\"".to_string(),
        body: "Today's deadline".to_string(),
        attribution: "NotoPlus".to_string(),
    };
    let xml = build_toast_xml(&payload);
    assert!(xml.contains("Review &lt;PR&gt; &amp; &quot;sync&quot;"));
    assert!(xml.contains("Today&apos;s deadline"));
    assert!(xml.contains("<text placement=\"attribution\">NotoPlus</text>"));
    assert!(
        build_toast_xml_with_audio(&payload, ToastAudioMode::Silent)
            .contains("<audio silent=\"true\"/>")
    );
    assert!(
        build_toast_xml_with_audio(&payload, ToastAudioMode::Chime)
            .contains("ms-winsoundevent:Notification.Reminder")
    );
    assert!(
        build_toast_xml_with_audio(&payload, ToastAudioMode::Pop)
            .contains("ms-winsoundevent:Notification.IM")
    );
    assert!(
        build_toast_xml_with_audio(&payload, ToastAudioMode::Subtle)
            .contains("ms-winsoundevent:Notification.Default")
    );

    let err = send_local_task_toast(&TaskToastPayload {
        title: "   ".to_string(),
        body: String::new(),
        attribution: String::new(),
    });
    assert!(err.is_err());

    let sample = TaskToastPayload {
        title: "Ping".to_string(),
        body: "Body".to_string(),
        attribution: "NotoPlus".to_string(),
    };
    assert!(
        build_toast_xml_with_audio(&sample, ToastAudioMode::Silent)
            .contains("<audio silent=\"true\"/>")
    );
    assert!(
        build_toast_xml_with_audio(&sample, ToastAudioMode::Chime)
            .contains("ms-winsoundevent:Notification.Reminder")
    );
    assert!(
        build_toast_xml_with_audio(&sample, ToastAudioMode::Pop)
            .contains("ms-winsoundevent:Notification.IM")
    );
    assert!(
        build_toast_xml_with_audio(&sample, ToastAudioMode::Subtle)
            .contains("ms-winsoundevent:Notification.Default")
    );
}

#[test]
fn task_toast_alarm_xml_includes_actions_and_looping_audio() {
    let sample = TaskToastPayload {
        title: "Wake up".to_string(),
        body: "07:00 • Personal".to_string(),
        attribution: "Personal".to_string(),
    };
    let alarm_xml = build_toast_xml_with_alarm(&sample, ToastAudioMode::Chime, true);
    assert!(alarm_xml.contains("<toast scenario=\"alarm\">"));
    assert!(alarm_xml.contains("arguments=\"snooze\""));
    assert!(alarm_xml.contains("arguments=\"dismiss\""));
    assert!(alarm_xml.contains("ms-winsoundevent:Notification.Looping.Alarm"));
    assert!(alarm_xml.contains("loop=\"true\""));

    let silent_alarm_xml = build_toast_xml_with_alarm(&sample, ToastAudioMode::Silent, true);
    assert!(silent_alarm_xml.contains("<toast scenario=\"alarm\">"));
    assert!(silent_alarm_xml.contains("arguments=\"dismiss\""));
    assert!(silent_alarm_xml.contains("<audio silent=\"true\"/>"));
}

#[test]
fn vault_attachment_validation_blocks_traversal_executables_and_outside_paths() {
    let tmp = tempfile::tempdir();
    assert!(tmp.is_ok());
    let Ok(dir) = tmp else { return };
    let vault = dir.path().join("Vault");
    let attachments = vault.join("attachments");
    let tasks_dir = vault.join("task");
    assert!(std::fs::create_dir_all(&attachments).is_ok());
    assert!(std::fs::create_dir_all(&tasks_dir).is_ok());

    let valid_pdf = attachments.join("guide.pdf");
    let unsafe_bat = attachments.join("evil.bat");
    let secret_outside = dir.path().join("secret.txt");
    let tasks_json = tasks_dir.join("tasks.json");
    assert!(std::fs::write(&valid_pdf, b"%PDF-1.4").is_ok());
    assert!(std::fs::write(&unsafe_bat, b"@echo off").is_ok());
    assert!(std::fs::write(&secret_outside, b"secret").is_ok());
    assert!(std::fs::write(&tasks_json, b"{}").is_ok());

    let resolved = resolve_safe_vault_attachment(&vault, "attachments/guide.pdf");
    assert!(resolved.is_ok());

    for bad in [
        "",
        "../secret.txt",
        "attachments/../../secret.txt",
        "attachments\\..\\..\\secret.txt",
        "task/tasks.json",
        "C:\\Windows\\win.ini",
        "attachments/evil.bat",
        "attachments/missing.png",
    ] {
        assert!(
            resolve_safe_vault_attachment(&vault, bad).is_err(),
            "Expected path rejection for `{bad}`"
        );
        assert!(
            open_vault_attachment(&vault, bad).is_err(),
            "Expected open_vault_attachment rejection for `{bad}`"
        );
    }
}
