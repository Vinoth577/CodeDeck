//! Typed, non-secret API errors.

use codedeck_core::StateError;
use serde::{Deserialize, Serialize};

use super::JobError;

/// Stable error categories crossing the Product API/FFI boundary.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiErrorCode {
    Content,
    State,
    Jobs,
    CaptchaInput,
    InvalidInput,
}

/// Non-secret error returned by the Product API.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, thiserror::Error)]
#[error("{message}")]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: String,
}

impl ApiError {
    pub(super) fn content() -> Self {
        Self {
            code: ApiErrorCode::Content,
            message: "the local corpus could not be loaded".to_owned(),
        }
    }

    pub(super) fn captcha_input() -> Self {
        Self {
            code: ApiErrorCode::CaptchaInput,
            message: "the captcha image path could not be read".to_owned(),
        }
    }
}

impl From<StateError> for ApiError {
    fn from(error: StateError) -> Self {
        let message = match error {
            StateError::Storage(_) => "local state storage is unavailable",
            StateError::Encoding(_) => "local state data is invalid",
            StateError::UnsupportedVersion(_) => "local state version is unsupported",
            StateError::Invalid(_) | StateError::InvalidActivityDate(_) => {
                "the requested state operation is invalid"
            }
        };
        Self {
            code: ApiErrorCode::State,
            message: message.to_owned(),
        }
    }
}

impl From<JobError> for ApiError {
    fn from(error: JobError) -> Self {
        Self {
            code: ApiErrorCode::Jobs,
            message: error.to_string(),
        }
    }
}
