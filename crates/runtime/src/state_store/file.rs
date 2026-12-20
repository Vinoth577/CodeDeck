use std::fs;

use codedeck_core::{StateError, UserState};

use super::JsonStateStore;

impl JsonStateStore {
    pub(super) fn load_unlocked(&self) -> Result<UserState, StateError> {
        match fs::read(&self.inner.path) {
            Ok(bytes) => {
                let state: UserState = serde_json::from_slice(&bytes)
                    .map_err(|error| StateError::Encoding(error.to_string()))?;
                state.validate()?;
                Ok(state)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(UserState::default()),
            Err(error) => Err(StateError::Storage(error.to_string())),
        }
    }

    pub(super) fn persist_unlocked(&self, state: &UserState) -> Result<(), StateError> {
        state.validate()?;
        let bytes = serde_json::to_vec_pretty(state)
            .map_err(|error| StateError::Encoding(error.to_string()))?;
        codedeck_fs::write_private_atomic(&self.inner.path, &bytes)
            .map_err(|error| StateError::Storage(error.to_string()))
    }
}
