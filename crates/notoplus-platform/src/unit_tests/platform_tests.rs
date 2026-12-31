use crate::{
    AlarmToastActions, AlarmUriCommand, TASKS_START_MINIMIZED_FLAG, TaskToastPayload,
    ToastAudioMode, build_toast_xml, build_toast_xml_with_alarm,
    build_toast_xml_with_alarm_actions, build_toast_xml_with_audio, format_startup_command,
    open_external_url, open_vault_attachment, parse_nototasks_alarm_uri,
    resolve_safe_vault_attachment, send_local_task_toast, startup_command_has_flag,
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

    let actions = AlarmToastActions {
        task_id: "task-abc 1".to_string(),
        reminder_id: "rem-99".to_string(),
        complete_label: "Hoàn thành".to_string(),
        dismiss_label: "Tắt".to_string(),
    };
    let with_complete =
        build_toast_xml_with_alarm_actions(&sample, ToastAudioMode::Chime, true, Some(&actions));
    assert!(with_complete.contains("content=\"Hoàn thành\""));
    assert!(with_complete.contains("content=\"Tắt\""));
    assert!(with_complete.contains("activationType=\"protocol\""));
    assert!(
        with_complete
            .contains("nototasks://alarm?act=complete&amp;tid=task-abc%201&amp;rid=rem-99")
    );
    assert_eq!(
        parse_nototasks_alarm_uri("nototasks://alarm?act=complete&tid=task-abc%201&rid=rem-99"),
        Some(AlarmUriCommand::Complete {
            task_id: "task-abc 1".to_string(),
        })
    );
    assert_eq!(
        parse_nototasks_alarm_uri("nototasks://alarm?act=dismiss&tid=t1&rid=r1"),
        Some(AlarmUriCommand::Dismiss {
            task_id: "t1".to_string(),
            reminder_id: Some("r1".to_string()),
        })
    );
    assert_eq!(
        parse_nototasks_alarm_uri("nototasks://alarm?act=snooze&tid=t1&rid=r1&mins=10"),
        Some(AlarmUriCommand::Snooze {
            task_id: "t1".to_string(),
            reminder_id: Some("r1".to_string()),
            minutes: 10,
        })
    );
    assert_eq!(
        parse_nototasks_alarm_uri("nototasks://alarm?act=complete&tid="),
        None
    );
    assert_eq!(
        parse_nototasks_alarm_uri("https://evil.example/alarm?act=complete&tid=1"),
        None
    );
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

#[test]
fn startup_command_formatting_and_flag_detection_handles_spaces_and_boundaries() {
    let exe =
        std::path::Path::new(r"C:\Users\Admin\AppData\Local\Programs\Noto Tasks\nototasks-d2d.exe");
    let plain = format_startup_command(exe, &[]);
    assert_eq!(
        plain,
        r#""C:\Users\Admin\AppData\Local\Programs\Noto Tasks\nototasks-d2d.exe""#
    );
    assert!(!startup_command_has_flag(
        &plain,
        TASKS_START_MINIMIZED_FLAG
    ));

    let minimized = format_startup_command(exe, &[TASKS_START_MINIMIZED_FLAG]);
    assert_eq!(
        minimized,
        r#""C:\Users\Admin\AppData\Local\Programs\Noto Tasks\nototasks-d2d.exe" --minimized"#
    );
    assert!(startup_command_has_flag(
        &minimized,
        TASKS_START_MINIMIZED_FLAG
    ));
    assert!(startup_command_has_flag(
        r#""C:\App\nototasks-d2d.exe" --MINIMIZED"#,
        TASKS_START_MINIMIZED_FLAG
    ));

    // Must not false-positive on substring flags or a folder name containing `--minimized`
    assert!(!startup_command_has_flag(
        r#""C:\Users\--minimized\nototasks-d2d.exe""#,
        TASKS_START_MINIMIZED_FLAG
    ));
    assert!(!startup_command_has_flag(
        r#""C:\App\nototasks-d2d.exe" --minimized-extra"#,
        TASKS_START_MINIMIZED_FLAG
    ));
    assert!(!startup_command_has_flag(&minimized, "   "));
}

#[test]
fn alarm_toast_tag_is_deterministic_compact_ascii_hex() {
    use crate::{ALARM_TOAST_GROUP, alarm_toast_tag};
    let t1 = alarm_toast_tag(
        "rec:c2676141-31ba-4c0b-b2de-1883e3b4d0a1:2026-12-31",
        "rem-1",
    );
    let t2 = alarm_toast_tag(
        "rec:c2676141-31ba-4c0b-b2de-1883e3b4d0a1:2026-12-31",
        "rem-1",
    );
    let t3 = alarm_toast_tag(
        "rec:c2676141-31ba-4c0b-b2de-1883e3b4d0a1:2026-12-31",
        "rem-2",
    );
    let t4 = alarm_toast_tag(
        "rec:c2676141-31ba-4c0b-b2de-1883e3b4d0a1:2027-01-01",
        "rem-1",
    );

    assert_eq!(t1, t2);
    assert_eq!(t1.len(), 16);
    assert!(t1.bytes().all(|b| b.is_ascii_hexdigit()));
    assert_ne!(t1, t3);
    assert_ne!(t1, t4);
    assert_eq!(ALARM_TOAST_GROUP, "nototasks-alarm");
}
