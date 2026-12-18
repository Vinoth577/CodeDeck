use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::Error;

/// Stable SkillRack problem identifier (`program_id` in statement frontmatter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ProgramId(u32);

impl ProgramId {
    /// Returns the numeric identifier.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl FromStr for ProgramId {
    type Err = Error;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        raw.trim()
            .parse::<u32>()
            .map(Self)
            .map_err(|_| Error::InvalidProgramId(raw.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_trimmed_positive_ids() {
        let id: ProgramId = " 7864 ".parse().expect("valid id");
        assert_eq!(id.get(), 7864);
    }

    #[test]
    fn rejects_non_numeric_ids() {
        assert_eq!(
            "abc".parse::<ProgramId>(),
            Err(Error::InvalidProgramId("abc".into()))
        );
    }
}
