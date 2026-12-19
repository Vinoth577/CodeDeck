use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Language {
    pub value: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Editor {
    pub kind: String,
    #[serde(skip)]
    pub view_state: String,
    #[serde(skip)]
    pub action: String,
    pub languages: Vec<Language>,
    pub selected_language: Option<String>,
    pub code_field: Option<String>,
    pub initial_code: String,
    pub blank_fields: Vec<String>,
    pub save_button: Option<String>,
    pub run_button: Option<String>,
    pub custom_toggle: Option<String>,
    pub run_execute: Option<String>,
    pub run_render: Option<String>,
    pub save_execute: Option<String>,
    #[serde(skip)]
    pub form_fields: BTreeMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_poll: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_execute: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot_render: Option<String>,
    pub solutions: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct RunResult {
    pub text: String,
    pub success: Option<bool>,
    pub custom: bool,
    pub polls: usize,
}
