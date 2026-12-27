use crate::auth_engine::MobileAuthEngine;
use crate::dto_habits::{
    HabitUpsertInputDto, MobileHabitFrequencyKind, MobileHabitGoalType, MobileHabitTimeOfDay,
};
use crate::error::MobileError;
use crate::keystore_bridge::AndroidSecretBridge;
use crate::tasks_engine::TasksMobileEngine;
use chrono::Local;
use notoplus_domain::recurrence::naive_date_to_local_midnight_ms;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::sync::Arc;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct InMemoryKeystore(Mutex<HashMap<(String, String), String>>);

impl AndroidSecretBridge for InMemoryKeystore {
    fn save_secret(
        &self,
        service: String,
        account: String,
        secret: String,
    ) -> Result<(), MobileError> {
        self.0.lock().insert((service, account), secret);
        Ok(())
    }
    fn load_secret(&self, service: String, account: String) -> Result<Option<String>, MobileError> {
        Ok(self.0.lock().get(&(service, account)).cloned())
    }
    fn delete_secret(&self, service: String, account: String) -> Result<(), MobileError> {
        self.0.lock().remove(&(service, account));
        Ok(())
    }
}

fn new_test_engine() -> Result<(tempfile::TempDir, TasksMobileEngine), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let vault = dir.path().to_string_lossy().to_string();
    let ks: Box<dyn AndroidSecretBridge> = Box::new(InMemoryKeystore(Mutex::new(HashMap::new())));
    let auth = Arc::new(MobileAuthEngine::new(vault.clone(), vault.clone(), ks)?);
    let eng = TasksMobileEngine::new(vault, auth)?;
    Ok((dir, eng))
}

#[test]
fn mobile_ffi_habit_crud_checkin_heatmap_and_alarm_complete() -> TestResult {
    let (_dir, eng) = new_test_engine()?;
    let today = Local::now().date_naive();
    let today_ms = naive_date_to_local_midnight_ms(today);

    let hid = eng.create_habit(HabitUpsertInputDto {
        name: "Drink Water".to_string(),
        description: Some("Stay hydrated".to_string()),
        icon: "heart".to_string(),
        color: "#10B981".to_string(),
        goal_type: MobileHabitGoalType::Count,
        target_value: 2,
        step_value: 1,
        unit: "cups".to_string(),
        frequency_kind: MobileHabitFrequencyKind::Daily,
        specific_days: vec![1, 2, 3, 4, 5],
        weekly_target: 7,
        time_of_day: MobileHabitTimeOfDay::Morning,
        reminder_enabled: true,
        reminder_hhmm: "23:59".to_string(),
        reminder_is_alarm: true,
    })?;

    let rows = eng.list_habits_for_date(today_ms, false);
    assert_eq!(rows.len(), 1);
    assert!(!rows[0].is_done);

    let alarms = eng.compute_upcoming_alarms(72);
    let hab_alarm = alarms
        .iter()
        .find(|a| a.alarm_id.starts_with(&format!("hab:{hid}:")));
    assert!(hab_alarm.is_some_and(|a| a.is_alarm));

    assert_eq!(eng.increment_habit_log(hid.clone(), today_ms, 1)?, 1);
    assert_eq!(eng.increment_habit_log(hid.clone(), today_ms, 1)?, 2);

    let detail = eng
        .get_habit_detail(hid.clone(), today_ms, 8)
        .ok_or("missing habit detail")?;
    assert!(detail.row.is_done);
    assert_eq!(detail.row.current_streak, 1);
    assert_eq!(detail.heatmap.len(), 8 * 7);

    let check_id = eng.create_habit(HabitUpsertInputDto {
        name: "Meditate".to_string(),
        description: None,
        icon: "flame".to_string(),
        color: "#4772FA".to_string(),
        goal_type: MobileHabitGoalType::Check,
        target_value: 1,
        step_value: 1,
        unit: String::new(),
        frequency_kind: MobileHabitFrequencyKind::Daily,
        specific_days: vec![],
        weekly_target: 7,
        time_of_day: MobileHabitTimeOfDay::Anytime,
        reminder_enabled: true,
        reminder_hhmm: "23:59".to_string(),
        reminder_is_alarm: false,
    })?;

    let ymd = today.format("%Y-%m-%d").to_string();
    let alarm_id = format!("hab:{check_id}:{ymd}");
    assert!(eng.handle_alarm_action(alarm_id, "COMPLETE".to_string(), 10)?);
    let after = eng
        .get_habit_detail(check_id, today_ms, 4)
        .ok_or("missing check habit detail")?;
    assert!(after.row.is_done);

    eng.delete_habit(hid)?;
    assert_eq!(eng.list_habits_for_date(today_ms, true).len(), 1);
    Ok(())
}
