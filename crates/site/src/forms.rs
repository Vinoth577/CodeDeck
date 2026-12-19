use codedeck_http::JsfForm;

use crate::{ErrorCode, SiteError, SiteResult};

/// Parses all HTML forms into JSF form descriptors.
#[must_use]
pub fn parse_forms(html: &str) -> Vec<JsfForm> {
    JsfForm::parse_all(html)
}

/// Finds the first form containing a control with the given field name.
#[must_use]
pub fn find_form_with_field(html: &str, field_name: &str) -> Option<JsfForm> {
    let forms = parse_forms(html);
    JsfForm::find_with_field(&forms, field_name).cloned()
}

/// Returns a form's ViewState as a string error for domain mapping.
pub fn form_view_state(form: &JsfForm, code: ErrorCode) -> SiteResult<String> {
    form.view_state().map(str::to_owned).map_err(|_| {
        SiteError::new(
            code,
            format!("form {:?} has no jakarta.faces.ViewState", form.id),
        )
    })
}

/// All form fields as a deduplicated name/value list (last value wins).
#[must_use]
pub fn form_data(form: &JsfForm) -> Vec<(String, String)> {
    let mut data: Vec<(String, String)> = Vec::new();
    for field in &form.fields {
        set_field(&mut data, &field.name, &field.value);
    }
    data
}

/// Builds the browser-exact payload for a clicked JSF command button.
pub fn button_payload(
    form: &JsfForm,
    button_id: &str,
    code: ErrorCode,
) -> SiteResult<Vec<(String, String)>> {
    if !form.fields.iter().any(|field| field.name == button_id) {
        return Err(SiteError::new(
            code,
            format!("form {:?} has no button {button_id:?}", form.id),
        ));
    }
    form.button_payload(button_id)
        .map_err(|error| SiteError::new(code, error.to_string()))
}

/// Inserts or replaces one form field in a payload list.
pub fn set_field(fields: &mut Vec<(String, String)>, name: &str, value: &str) {
    if let Some((_, existing)) = fields.iter_mut().find(|(key, _)| key == name) {
        *existing = value.to_owned();
    } else {
        fields.push((name.to_owned(), value.to_owned()));
    }
}
