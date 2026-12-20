//! Verified account loading, credential helpers, and fixed batch partitions.

use std::path::PathBuf;

use serde::Deserialize;

#[derive(Clone, Deserialize)]
pub struct VerifiedAccount {
    pub reg: String,
    pub phone: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub login_id: Option<String>,
}

impl VerifiedAccount {
    /// Login id: verified username, stored login id, else the college suffix.
    pub fn username(&self) -> String {
        for candidate in [self.username.as_deref(), self.login_id.as_deref()] {
            if let Some(id) = candidate.map(str::trim).filter(|value| !value.is_empty()) {
                return id.to_owned();
            }
        }
        format!("{}@vec", self.reg.trim())
    }

    /// Password is the phone number digits, without spaces or the +91 prefix.
    pub fn password(&self) -> String {
        let digits: String = self.phone.chars().filter(char::is_ascii_digit).collect();
        match digits.strip_prefix("91") {
            Some(rest) if digits.len() > 10 => rest.to_owned(),
            _ => digits,
        }
    }

    /// Non-secret label for reports: enough to find the account, not to use it.
    pub fn label(&self) -> String {
        let reg = self.reg.trim();
        let prefix: String = reg.chars().take(3).collect();
        let suffix: String = reg
            .chars()
            .rev()
            .take(3)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        format!("{prefix}***{suffix}")
    }
}

fn accounts_file() -> Option<PathBuf> {
    std::env::var_os("CODDECK_LIVE_ACCOUNTS_FILE").map(PathBuf::from)
}

fn account_count(total: usize) -> usize {
    let Ok(raw) = std::env::var("CODDECK_LIVE_ACCOUNT_COUNT") else {
        return total;
    };
    if raw.trim().eq_ignore_ascii_case("all") {
        return total;
    }
    raw.trim()
        .parse::<usize>()
        .map(|count| count.min(total))
        .unwrap_or(total)
}

/// Loads and optionally filters/samples verified accounts; `None` when unset.
pub fn load_accounts() -> Option<Vec<VerifiedAccount>> {
    let path = accounts_file()?;
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("cannot read accounts file {}: {error}", path.display()));
    let mut accounts: Vec<VerifiedAccount> = serde_json::from_str(&text)
        .unwrap_or_else(|error| panic!("accounts file is not the expected JSON: {error}"));
    accounts.retain(|account| !account.reg.trim().is_empty() && !account.password().is_empty());
    if let Ok(filter) = std::env::var("CODDECK_LIVE_ACCOUNT_FILTER") {
        let filters: Vec<String> = filter
            .split(',')
            .map(|token| token.trim().to_owned())
            .filter(|token| !token.is_empty())
            .collect();
        accounts.retain(|account| {
            let label = account.label();
            filters
                .iter()
                .any(|token| account.reg.contains(token) || label.contains(token))
        });
    }
    let count = account_count(accounts.len());
    accounts.truncate(count);
    Some(accounts)
}

/// Stable round-robin partition across the full planned batch list.
pub fn partition_accounts(
    accounts: &[VerifiedAccount],
    batch_index: usize,
    batch_count: usize,
) -> Vec<VerifiedAccount> {
    assert!(batch_count > 0, "batch count must be positive");
    accounts
        .iter()
        .enumerate()
        .filter(|(index, _)| index % batch_count == batch_index)
        .map(|(_, account)| account.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(reg: &str, phone: &str) -> VerifiedAccount {
        VerifiedAccount {
            reg: reg.to_owned(),
            phone: phone.to_owned(),
            username: None,
            login_id: None,
        }
    }

    #[test]
    fn partition_round_robin_is_disjoint_and_complete() {
        let accounts: Vec<VerifiedAccount> = (0..8)
            .map(|index| account(&format!("reg{index}"), "9876543210"))
            .collect();
        let mut seen = 0usize;
        for batch in 0..3 {
            let slice = partition_accounts(&accounts, batch, 3);
            seen += slice.len();
            assert!(!slice.is_empty());
        }
        assert_eq!(seen, accounts.len());
        assert!(partition_accounts(&accounts, 3, 3).is_empty());
    }

    #[test]
    fn label_masks_most_of_the_registration() {
        let value = account("123456789012", "+91 98765 43210");
        assert_eq!(value.label(), "123***012");
        assert!(!value.label().contains("456789"));
    }
}
