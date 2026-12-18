//! Typed local product state. This module owns no file or network I/O.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::{Display, Formatter};

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

use crate::{CorpusId, SiteStatus};

const STATE_SCHEMA_VERSION: u32 = 1;

/// Validation or schema error for persisted product state.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum StateError {
    #[error("state storage failed: {0}")]
    Storage(String),
    #[error("state data could not be decoded or encoded: {0}")]
    Encoding(String),
    #[error("unsupported state schema version {0}")]
    UnsupportedVersion(u32),
    #[error("invalid state: {0}")]
    Invalid(String),
    #[error("invalid ISO activity date: {0}")]
    InvalidActivityDate(String),
}

/// A validated Gregorian calendar day serialized as `YYYY-MM-DD`.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct LocalDate(String);

impl LocalDate {
    pub fn parse(value: impl Into<String>) -> Result<Self, StateError> {
        let value = value.into();
        let bytes = value.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(StateError::InvalidActivityDate(value));
        }
        if !bytes[..4].iter().all(u8::is_ascii_digit)
            || !bytes[5..7].iter().all(u8::is_ascii_digit)
            || !bytes[8..].iter().all(u8::is_ascii_digit)
        {
            return Err(StateError::InvalidActivityDate(value));
        }
        let year = value[..4]
            .parse::<i32>()
            .map_err(|_| StateError::InvalidActivityDate(value.clone()))?;
        let month = value[5..7]
            .parse::<u32>()
            .map_err(|_| StateError::InvalidActivityDate(value.clone()))?;
        let day = value[8..10]
            .parse::<u32>()
            .map_err(|_| StateError::InvalidActivityDate(value.clone()))?;
        if year == 0 || !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return Err(StateError::InvalidActivityDate(value));
        }
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn day_number(&self) -> i64 {
        let year = self.0[..4].parse::<i64>().unwrap_or(1);
        let month = self.0[5..7].parse::<i64>().unwrap_or(1);
        let day = self.0[8..10].parse::<i64>().unwrap_or(1);
        let adjusted_year = year - i64::from(month <= 2);
        let era = adjusted_year.div_euclid(400);
        let year_of_era = adjusted_year - era * 400;
        let shifted_month = month + if month > 2 { -3 } else { 9 };
        let day_of_year = (153 * shifted_month + 2) / 5 + day - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        era * 146_097 + day_of_era
    }

    fn from_day_number(number: i64) -> Option<Self> {
        let era = number.div_euclid(146_097);
        let day_of_era = number - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let mut year = year_of_era + era * 400;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_prime = (5 * day_of_year + 2) / 153;
        let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
        let month = month_prime + if month_prime < 10 { 3 } else { -9 };
        year += i64::from(month <= 2);
        (1..=9999)
            .contains(&year)
            .then(|| Self(format!("{year:04}-{month:02}-{day:02}")))
    }

    #[must_use]
    pub fn previous_day(&self) -> Option<Self> {
        Self::from_day_number(self.day_number() - 1)
    }

    #[must_use]
    pub fn next_day(&self) -> Option<Self> {
        Self::from_day_number(self.day_number() + 1)
    }
}

impl Display for LocalDate {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Serialize for LocalDate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for LocalDate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::parse(value).map_err(serde::de::Error::custom)
    }
}

/// One recorded local execution attempt.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Attempt {
    pub id: u64,
    pub problem_id: CorpusId,
    pub verdict: String,
    pub runtime_ms: Option<u64>,
    pub language: Option<String>,
    pub mode: String,
    pub occurred_at_ms: u64,
    pub activity_date: LocalDate,
}

/// Fields supplied when recording an attempt. ID and timestamp are store-owned.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewAttempt {
    pub problem_id: CorpusId,
    pub verdict: String,
    pub runtime_ms: Option<u64>,
    pub language: Option<String>,
    pub mode: String,
    pub activity_date: LocalDate,
}

/// A code draft saved for a corpus item.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    pub language: String,
    pub code: String,
    pub updated_at_ms: u64,
}

/// UI appearance preference.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// M5 settings with a stable, versioned shape.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub appearance: Appearance,
    pub default_language: Option<String>,
    /// Daily reminder in 24-hour `HH:MM` local time.
    pub daily_reminder_time: Option<String>,
}

/// Versioned local user data, independent of its JSON file representation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UserState {
    pub schema_version: u32,
    pub next_attempt_id: u64,
    pub attempts: Vec<Attempt>,
    pub bookmarks: BTreeSet<CorpusId>,
    pub notes: BTreeMap<CorpusId, String>,
    pub drafts: BTreeMap<CorpusId, Draft>,
    /// `Unknown` is represented by absence from this map.
    pub site_status: BTreeMap<CorpusId, SiteStatus>,
    pub active_days: BTreeSet<LocalDate>,
    pub settings: Settings,
}

impl Default for UserState {
    fn default() -> Self {
        Self {
            schema_version: STATE_SCHEMA_VERSION,
            next_attempt_id: 1,
            attempts: Vec::new(),
            bookmarks: BTreeSet::new(),
            notes: BTreeMap::new(),
            drafts: BTreeMap::new(),
            site_status: BTreeMap::new(),
            active_days: BTreeSet::new(),
            settings: Settings::default(),
        }
    }
}

impl UserState {
    pub fn validate(&self) -> Result<(), StateError> {
        if self.schema_version != STATE_SCHEMA_VERSION {
            return Err(StateError::UnsupportedVersion(self.schema_version));
        }
        if self.next_attempt_id == 0 {
            return Err(StateError::Invalid(
                "next_attempt_id must be positive".to_owned(),
            ));
        }
        let mut attempt_ids = HashSet::with_capacity(self.attempts.len());
        let mut max_attempt_id = 0;
        for attempt in &self.attempts {
            if attempt.id == 0 || !attempt_ids.insert(attempt.id) {
                return Err(StateError::Invalid(
                    "attempt IDs must be unique and positive".to_owned(),
                ));
            }
            max_attempt_id = max_attempt_id.max(attempt.id);
            validate_corpus_id(&attempt.problem_id)?;
            validate_text("verdict", &attempt.verdict, 128)?;
            validate_text("mode", &attempt.mode, 64)?;
            if let Some(language) = &attempt.language {
                validate_text("language", language, 64)?;
            }
        }
        if self.next_attempt_id <= max_attempt_id {
            return Err(StateError::Invalid(
                "next_attempt_id must exceed every recorded attempt ID".to_owned(),
            ));
        }
        if self
            .site_status
            .values()
            .any(|status| *status == SiteStatus::Unknown)
        {
            return Err(StateError::Invalid(
                "unknown site status must be represented by absence".to_owned(),
            ));
        }
        for id in self
            .bookmarks
            .iter()
            .chain(self.notes.keys())
            .chain(self.drafts.keys())
            .chain(self.site_status.keys())
        {
            validate_corpus_id(id)?;
        }
        if self
            .attempts
            .iter()
            .any(|attempt| !self.active_days.contains(&attempt.activity_date))
        {
            return Err(StateError::Invalid(
                "every attempt activity date must be present in active_days".to_owned(),
            ));
        }
        if self.notes.values().any(String::is_empty) {
            return Err(StateError::Invalid(
                "empty notes must be omitted".to_owned(),
            ));
        }
        for draft in self.drafts.values() {
            validate_text("draft language", &draft.language, 64)?;
        }
        if let Some(language) = &self.settings.default_language {
            validate_text("default language", language, 64)?;
        }
        if let Some(time) = &self.settings.daily_reminder_time {
            validate_time(time)?;
        }
        Ok(())
    }

    /// Current streak, allowing the current day or immediately previous day as its head.
    #[must_use]
    pub fn current_streak(&self, today: &LocalDate) -> u32 {
        let start = if self.active_days.contains(today) {
            Some(today.clone())
        } else {
            today
                .previous_day()
                .filter(|yesterday| self.active_days.contains(yesterday))
        };
        let Some(mut day) = start else {
            return 0;
        };
        let mut streak = 0_u32;
        while self.active_days.contains(&day) {
            streak = streak.saturating_add(1);
            let Some(previous) = day.previous_day() else {
                break;
            };
            day = previous;
        }
        streak
    }

    /// Active local dates in an inclusive calendar range.
    #[must_use]
    pub fn calendar(&self, start: &LocalDate, end: &LocalDate) -> Vec<LocalDate> {
        if start > end {
            return Vec::new();
        }
        self.active_days
            .range(start.clone()..=end.clone())
            .cloned()
            .collect()
    }
}

/// Product-state mutation accepted by interchangeable persistence backends.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StateMutation {
    RecordAttempt(NewAttempt),
    AddBookmark(CorpusId),
    RemoveBookmark(CorpusId),
    SetNote {
        problem_id: CorpusId,
        text: String,
    },
    SaveDraft {
        problem_id: CorpusId,
        language: String,
        code: String,
    },
    DeleteDraft(CorpusId),
    SetSiteStatus {
        problem_id: CorpusId,
        status: SiteStatus,
    },
    SetSettings(Settings),
}

/// Storage contract implemented by JSON now and replaceable by `redb` later.
pub trait StateRepository: Send + Sync {
    fn snapshot(&self) -> Result<UserState, StateError>;
    fn apply(&self, mutation: StateMutation) -> Result<UserState, StateError>;
}

fn validate_text(name: &str, value: &str, max_chars: usize) -> Result<(), StateError> {
    if value.trim().is_empty()
        || value.chars().count() > max_chars
        || value.chars().any(char::is_control)
    {
        return Err(StateError::Invalid(format!(
            "{name} must be non-empty, control-free, and at most {max_chars} characters"
        )));
    }
    Ok(())
}

fn validate_time(time: &str) -> Result<(), StateError> {
    let bytes = time.as_bytes();
    if bytes.len() != 5
        || bytes[2] != b':'
        || !bytes[0..2].iter().all(u8::is_ascii_digit)
        || !bytes[3..5].iter().all(u8::is_ascii_digit)
        || (bytes[0] - b'0') * 10 + (bytes[1] - b'0') > 23
        || (bytes[3] - b'0') * 10 + (bytes[4] - b'0') > 59
    {
        return Err(StateError::Invalid(
            "daily_reminder_time must use HH:MM from 00:00 to 23:59".to_owned(),
        ));
    }
    Ok(())
}

fn validate_corpus_id(id: &CorpusId) -> Result<(), StateError> {
    CorpusId::parse(id.as_str())
        .map(|_| ())
        .map_err(|error| StateError::Invalid(format!("invalid corpus ID: {error}")))
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_gregorian_dates_and_rolls_across_months_and_leap_days() {
        assert!(LocalDate::parse("2025-02-29").is_err());
        assert!(LocalDate::parse("2024-02-29").is_ok());
        assert_eq!(
            LocalDate::parse("2024-03-01")
                .unwrap()
                .previous_day()
                .unwrap()
                .as_str(),
            "2024-02-29"
        );
        assert_eq!(
            LocalDate::parse("2025-03-01")
                .unwrap()
                .previous_day()
                .unwrap()
                .as_str(),
            "2025-02-28"
        );
        assert_eq!(
            LocalDate::parse("2025-01-01")
                .unwrap()
                .previous_day()
                .unwrap()
                .as_str(),
            "2024-12-31"
        );
    }

    #[test]
    fn computes_streaks_and_inclusive_calendar_ranges() {
        let mut state = UserState::default();
        for value in ["2025-01-01", "2025-01-02", "2025-01-04"] {
            state.active_days.insert(LocalDate::parse(value).unwrap());
        }
        assert_eq!(
            state.current_streak(&LocalDate::parse("2025-01-04").unwrap()),
            1
        );
        assert_eq!(
            state.current_streak(&LocalDate::parse("2025-01-05").unwrap()),
            1
        );
        assert_eq!(
            state.current_streak(&LocalDate::parse("2025-01-06").unwrap()),
            0
        );
        assert_eq!(
            state
                .calendar(
                    &LocalDate::parse("2025-01-02").unwrap(),
                    &LocalDate::parse("2025-01-04").unwrap()
                )
                .len(),
            2
        );
        assert!(
            state
                .calendar(
                    &LocalDate::parse("2025-01-05").unwrap(),
                    &LocalDate::parse("2025-01-01").unwrap()
                )
                .is_empty()
        );
    }

    #[test]
    fn validates_settings_and_unknown_status_representation() {
        let mut state = UserState {
            settings: Settings {
                daily_reminder_time: Some("25:00".to_owned()),
                ..Settings::default()
            },
            ..UserState::default()
        };
        assert!(state.validate().is_err());
        state.settings = Settings::default();
        state.site_status.insert(
            CorpusId::parse("123".to_owned()).unwrap(),
            SiteStatus::Unknown,
        );
        assert!(state.validate().is_err());
    }
}
