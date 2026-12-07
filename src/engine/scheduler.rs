use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Recurrence cadence for a scheduled load test task.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScheduleRecurrence {
    Once,
    Hourly,
    Daily,
    Weekly,
}

/// Lifecycle state of a scheduled load test task.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ScheduleStatus {
    Scheduled,
    Completed,
    Paused,
}

/// Persisted scheduled test task configuration and next-run state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScheduledTestTask {
    pub id: String,
    pub name: String,
    pub scenario_yaml: String,
    pub recurrence: ScheduleRecurrence,
    pub next_run_at: DateTime<Utc>,
    pub last_run_at: Option<DateTime<Utc>>,
    pub run_count: u64,
    pub status: ScheduleStatus,
}

impl ScheduledTestTask {
    /// Creates a new scheduled test task.
    #[must_use]
    pub fn new(
        name: String,
        scenario_yaml: String,
        recurrence: ScheduleRecurrence,
        next_run_at: DateTime<Utc>,
    ) -> Self {
        Self {
            id: format!("sched-{}", &Uuid::new_v4().to_string()[..8]),
            name,
            scenario_yaml,
            recurrence,
            next_run_at,
            last_run_at: None,
            run_count: 0,
            status: ScheduleStatus::Scheduled,
        }
    }

    /// Returns true if the task is due for execution at `now`.
    #[must_use]
    pub fn is_due(&self, now: DateTime<Utc>) -> bool {
        self.status == ScheduleStatus::Scheduled && self.next_run_at <= now
    }

    /// Marks the task as executed at `now` and advances `next_run_at` per recurrence.
    pub fn mark_executed(&mut self, now: DateTime<Utc>) {
        self.last_run_at = Some(now);
        self.run_count += 1;
        match self.recurrence {
            ScheduleRecurrence::Once => {
                self.status = ScheduleStatus::Completed;
            }
            ScheduleRecurrence::Hourly => {
                self.next_run_at = now + Duration::hours(1);
            }
            ScheduleRecurrence::Daily => {
                self.next_run_at = now + Duration::days(1);
            }
            ScheduleRecurrence::Weekly => {
                self.next_run_at = now + Duration::weeks(1);
            }
        }
    }
}

/// Filters all due tasks from `tasks` at `now`.
#[must_use]
pub fn find_due_tasks(tasks: &[ScheduledTestTask], now: DateTime<Utc>) -> Vec<String> {
    tasks
        .iter()
        .filter(|t| t.is_due(now))
        .map(|t| t.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_recurrence_progression() {
        let now = Utc::now();
        let mut once = ScheduledTestTask::new(
            "One-off".into(),
            "execution: []".into(),
            ScheduleRecurrence::Once,
            now - Duration::seconds(5),
        );
        assert!(once.is_due(now));
        once.mark_executed(now);
        assert_eq!(once.status, ScheduleStatus::Completed);
        assert_eq!(once.run_count, 1);
        assert!(!once.is_due(now));

        let mut hourly = ScheduledTestTask::new(
            "Hourly".into(),
            "execution: []".into(),
            ScheduleRecurrence::Hourly,
            now - Duration::seconds(1),
        );
        hourly.mark_executed(now);
        assert_eq!(hourly.status, ScheduleStatus::Scheduled);
        assert_eq!(hourly.next_run_at, now + Duration::hours(1));
    }
}
