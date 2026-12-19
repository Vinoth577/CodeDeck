use codedeck_parsers::{HtmlChild, HtmlDocument, HtmlNode, parse_html};
use url::Url;

use crate::HttpError;

pub const VIEWSTATE_FIELD: &str = "jakarta.faces.ViewState";
pub const PARTIAL_AJAX: &str = "jakarta.faces.partial.ajax";
pub const PARTIAL_SOURCE: &str = "jakarta.faces.source";
pub const PARTIAL_EXECUTE: &str = "jakarta.faces.partial.execute";
pub const PARTIAL_RENDER: &str = "jakarta.faces.partial.render";
pub const PARTIAL_BEHAVIOR_EVENT: &str = "jakarta.faces.behavior.event";

/// JSF submit marker pair for a form marker id such as `code_SUBMIT`.
#[must_use]
pub fn submit_field(marker: &str) -> (String, String) {
    (marker.to_owned(), "1".to_owned())
}

/// An HTML form field retained in source order.
#[derive(Clone, Eq, PartialEq)]
pub struct FormField {
    pub name: String,
    pub value: String,
}

/// A JSF form with extracted controls and its original action/method.
#[derive(Clone, Eq, PartialEq)]
pub struct JsfForm {
    pub id: String,
    pub action: Option<String>,
    pub method: String,
    pub fields: Vec<FormField>,
}

impl JsfForm {
    /// Parses forms and their named controls from HTML in source order.
    #[must_use]
    pub fn parse_all(html: &str) -> Vec<Self> {
        let document = parse_html(html);
        document
            .iter_nodes(document.root())
            .into_iter()
            .filter(|id| document.node(*id).is_some_and(|node| node.tag == "form"))
            .map(|id| parse_form(&document, id))
            .collect()
    }

    /// Finds a form containing a control with the given name.
    #[must_use]
    pub fn find_with_field<'a>(forms: &'a [Self], name: &str) -> Option<&'a Self> {
        forms
            .iter()
            .find(|form| form.fields.iter().any(|field| field.name == name))
    }

    /// Returns the current JSF ViewState or a typed missing-state error.
    pub fn view_state(&self) -> Result<&str, HttpError> {
        self.fields
            .iter()
            .rev()
            .find(|field| field.name == VIEWSTATE_FIELD)
            .map(|field| field.value.as_str())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| HttpError::MissingViewState(self.id.clone()))
    }

    /// Builds the browser-equivalent payload for a named command button.
    pub fn button_payload(&self, button_id: &str) -> Result<Vec<(String, String)>, HttpError> {
        self.view_state()?;
        if !self.fields.iter().any(|field| field.name == button_id) {
            return Err(HttpError::MissingFormField {
                form: self.id.clone(),
                field: button_id.to_owned(),
            });
        }
        let mut payload = Vec::new();
        for field in &self.fields {
            if field.name == VIEWSTATE_FIELD || field.name.ends_with("_SUBMIT") {
                set_field(&mut payload, &field.name, &field.value);
            }
        }
        set_field(&mut payload, button_id, button_id);
        Ok(payload)
    }

    /// Builds a partial-Ajax payload while retaining the form's submit markers.
    pub fn ajax_payload(
        &self,
        source: &str,
        execute: &str,
        render: &str,
        overrides: &[(String, String)],
    ) -> Result<Vec<(String, String)>, HttpError> {
        let mut payload = Vec::new();
        for field in &self.fields {
            if field.name == VIEWSTATE_FIELD || field.name.ends_with("_SUBMIT") {
                set_field(&mut payload, &field.name, &field.value);
            }
        }
        for (name, value) in overrides {
            set_field(&mut payload, name, value);
        }
        set_field(&mut payload, "jakarta.faces.partial.ajax", "true");
        set_field(&mut payload, "jakarta.faces.source", source);
        set_field(
            &mut payload,
            "jakarta.faces.partial.execute",
            &pf_list(execute),
        );
        set_field(
            &mut payload,
            "jakarta.faces.partial.render",
            &pf_list(render),
        );
        set_field(&mut payload, VIEWSTATE_FIELD, self.view_state()?);
        Ok(payload)
    }

    /// Resolves a relative form action against the page URL; absent action posts to the page.
    pub fn action_url(&self, page_url: &Url) -> Result<Url, HttpError> {
        match self.action.as_deref().filter(|action| !action.is_empty()) {
            Some(action) => page_url
                .join(action)
                .map_err(|error| HttpError::InvalidUrl(error.to_string())),
            None => Ok(page_url.clone()),
        }
    }
}

/// Normalizes comma- or whitespace-separated JSF component IDs to spaces.
#[must_use]
pub fn pf_list(value: &str) -> String {
    value
        .replace(',', " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Options for one PrimeFaces datatable paginator request.
#[derive(Clone, Eq, PartialEq)]
pub struct PaginatorRequest {
    pub table_id: String,
    pub view_state: String,
    pub form_marker: String,
    pub first: Option<usize>,
    pub rows: Option<usize>,
    pub render: Option<String>,
    pub events: bool,
    pub table_value: bool,
    pub encode_feature: bool,
    pub extra: Vec<(String, String)>,
}

/// Builds the PrimeFaces datatable page payload used by the reference CLI.
pub fn paginator_payload(request: &PaginatorRequest) -> Result<Vec<(String, String)>, HttpError> {
    if request.first.is_some() != request.rows.is_some() {
        return Err(HttpError::InvalidPaginator);
    }
    let mut payload = vec![
        ("jakarta.faces.partial.ajax".to_owned(), "true".to_owned()),
        ("jakarta.faces.source".to_owned(), request.table_id.clone()),
        (
            "jakarta.faces.partial.execute".to_owned(),
            request.table_id.clone(),
        ),
        (
            "jakarta.faces.partial.render".to_owned(),
            request
                .render
                .clone()
                .unwrap_or_else(|| request.table_id.clone()),
        ),
    ];
    if request.events {
        set_field(&mut payload, "jakarta.faces.behavior.event", "page");
        set_field(&mut payload, "jakarta.faces.partial.event", "page");
    }
    if request.table_value {
        set_field(&mut payload, &request.table_id, &request.table_id);
    }
    if let (Some(first), Some(rows)) = (request.first, request.rows) {
        set_field(
            &mut payload,
            &format!("{}_pagination", request.table_id),
            "true",
        );
        set_field(
            &mut payload,
            &format!("{}_skipChildren", request.table_id),
            "true",
        );
        set_field(
            &mut payload,
            &format!("{}_first", request.table_id),
            &first.to_string(),
        );
        set_field(
            &mut payload,
            &format!("{}_rows", request.table_id),
            &rows.to_string(),
        );
    }
    if request.encode_feature {
        set_field(
            &mut payload,
            &format!("{}_encodeFeature", request.table_id),
            "true",
        );
    }
    for (name, value) in &request.extra {
        set_field(&mut payload, name, value);
    }
    set_field(&mut payload, &request.form_marker, "1");
    set_field(&mut payload, VIEWSTATE_FIELD, &request.view_state);
    Ok(payload)
}

fn parse_form(document: &HtmlDocument, id: usize) -> JsfForm {
    let Some(node) = document.node(id) else {
        return JsfForm {
            id: String::new(),
            action: None,
            method: "get".to_owned(),
            fields: Vec::new(),
        };
    };
    let mut fields = Vec::new();
    for child in document.iter_nodes(id).into_iter().skip(1) {
        let Some(control) = document.node(child) else {
            continue;
        };
        if !["input", "button", "select", "textarea"].contains(&control.tag.as_str()) {
            continue;
        }
        let Some(name) = control.attrs.get("name") else {
            continue;
        };
        fields.push(FormField {
            name: name.clone(),
            value: control_value(document, control, child),
        });
    }
    JsfForm {
        id: node.attrs.get("id").cloned().unwrap_or_default(),
        action: node.attrs.get("action").cloned(),
        method: node
            .attrs
            .get("method")
            .map_or_else(|| "get".to_owned(), |method| method.to_ascii_lowercase()),
        fields,
    }
}

fn control_value(document: &HtmlDocument, node: &HtmlNode, id: usize) -> String {
    match node.tag.as_str() {
        "textarea" => {
            let mut text = String::new();
            append_control_text(document, id, &mut text);
            text
        }
        "select" => document
            .iter_nodes(id)
            .into_iter()
            .skip(1)
            .filter_map(|option_id| document.node(option_id))
            .find(|option| option.tag == "option" && option.attrs.contains_key("selected"))
            .and_then(|option| option.attrs.get("value"))
            .cloned()
            .unwrap_or_default(),
        _ => node.attrs.get("value").cloned().unwrap_or_default(),
    }
}

/// Inserts or replaces one form field in a payload list.
pub fn set_field(fields: &mut Vec<(String, String)>, name: &str, value: &str) {
    if let Some((_, existing)) = fields.iter_mut().find(|(key, _)| key == name) {
        *existing = value.to_owned();
    } else {
        fields.push((name.to_owned(), value.to_owned()));
    }
}

fn append_control_text(document: &HtmlDocument, id: usize, output: &mut String) {
    let Some(node) = document.node(id) else {
        return;
    };
    for child in &node.children {
        match child {
            HtmlChild::Text(text) => output.push_str(text),
            HtmlChild::Element(child_id) => append_control_text(document, *child_id, output),
        }
    }
}
