//! HTTP and JSF primitives for offline-tested execution flows.

#![forbid(unsafe_code)]

mod client;
mod form;
mod queue;

pub use client::{CookieStore, HttpClient, HttpResponse, RetryPolicy};
pub use form::{
    FormField, JsfForm, PARTIAL_AJAX, PARTIAL_BEHAVIOR_EVENT, PARTIAL_EXECUTE, PARTIAL_RENDER,
    PARTIAL_SOURCE, PaginatorRequest, VIEWSTATE_FIELD, paginator_payload, pf_list, set_field,
    submit_field,
};
pub use queue::{RateLimitConfig, RequestQueue};

use thiserror::Error;

/// Failure from transport setup, HTTP I/O, JSF form construction, or cancellation.
#[derive(Clone, Debug, Error, Eq, PartialEq)]
pub enum HttpError {
    #[error("HTTP client setup failed: {0}")]
    Build(String),
    #[error("HTTP transport failed: {0}")]
    Transport(String),
    #[error("HTTP response body was not UTF-8: {0}")]
    Body(String),
    #[error("operation cancelled")]
    Cancelled,
    #[error("HTTP request task failed: {0}")]
    Task(String),
    #[error("invalid URL: {0}")]
    InvalidUrl(String),
    #[error("invalid rate-limit configuration")]
    InvalidRateLimit,
    #[error("form {0:?} has no non-empty {VIEWSTATE_FIELD}")]
    MissingViewState(String),
    #[error("form {form:?} has no control named {field:?}")]
    MissingFormField { form: String, field: String },
    #[error("paginator first and rows values must be provided together")]
    InvalidPaginator,
}

#[cfg(test)]
mod tests;
