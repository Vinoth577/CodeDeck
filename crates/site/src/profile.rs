use std::sync::LazyLock;

use codedeck_parsers::{HtmlDocument, html_to_text, parse_html};
use regex::Regex;
use serde::Serialize;

use crate::client::{GATE_PASSWORD_PLACEHOLDER, PROFILE_PATH, SiteClient};
use crate::forms::{find_form_with_field, form_data, form_view_state, set_field};
use crate::session::identity_regex;
use crate::{ErrorCode, SiteError, SiteResult};

const PROFILE_PASSWORD_FIELD: &str = "j_id_3i:j_id_3l";

static DATE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\d{2}-\d{2}-\d{4} \d{2}:\d{2}").expect("static date regex is valid")
});
static PLAN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(.+):\s*(Yes|No)$").expect("static plan regex is valid"));
static EMAIL_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"name="[^"]*:email"[^>]*value="([^"]*)""#)
        .expect("static email name regex is valid")
});
static EMAIL_PH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"value="([^"]*)"[^>]*placeholder="Password Recovery Email""#)
        .expect("static email placeholder regex is valid")
});

#[derive(Clone, Debug, Default, Serialize)]
pub struct ProfileInfo {
    pub name: Option<String>,
    pub login_id: Option<String>,
    pub user_id: Option<String>,
    pub resume_id: Option<String>,
    pub registration: Option<String>,
    pub profile_url: Option<String>,
    pub valid_till: Option<String>,
    pub recovery_email: Option<String>,
    pub plans: Vec<(String, String)>,
    pub college: Option<String>,
    pub degree: Option<String>,
    pub mentor: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Certificate {
    pub title: String,
    pub date: Option<String>,
    pub url: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ResumeInfo {
    pub gender: Option<String>,
    pub stats: Vec<(String, String)>,
    pub certificates: Vec<Certificate>,
}

/// Unlocks the `Your Current Password` profile gate once and returns its HTML.
pub async fn unlock_profile(client: &SiteClient, password: &str) -> SiteResult<String> {
    let response = client.get(PROFILE_PATH).await.map_err(|error| {
        SiteError::auth(format!("profile page request failed: {}", error.message))
    })?;
    let status = response.status();
    let page = response
        .text()
        .await
        .map_err(|error| SiteError::auth(format!("profile page read failed: {error}")))?;
    if page.contains("name=\"j_password\"") && !page.contains("Logout") {
        return Err(SiteError::auth(
            "session expired -- run 'codedeck-skillrack login'",
        ));
    }
    if status != reqwest::StatusCode::OK {
        return Err(SiteError::auth(format!(
            "profile page returned HTTP {}",
            status.as_u16()
        )));
    }
    let Some(form) = find_form_with_field(&page, PROFILE_PASSWORD_FIELD) else {
        if !page.contains(GATE_PASSWORD_PLACEHOLDER) {
            return Ok(page);
        }
        return Err(SiteError::new(
            ErrorCode::Profile,
            "could not find the profile password form",
        ));
    };
    let view_state = form_view_state(&form, ErrorCode::Profile)?;
    let mut data = form_data(&form);
    set_field(&mut data, PROFILE_PASSWORD_FIELD, password);
    set_field(&mut data, codedeck_http::VIEWSTATE_FIELD, &view_state);
    let response = client
        .post_form(PROFILE_PATH, &data)
        .await
        .map_err(|error| {
            SiteError::auth(format!("profile gate request failed: {}", error.message))
        })?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| SiteError::auth(format!("profile gate read failed: {error}")))?;
    if body.contains("name=\"j_password\"") && !body.contains("Logout") {
        return Err(SiteError::auth(
            "session expired -- run 'codedeck-skillrack login'",
        ));
    }
    if status != reqwest::StatusCode::OK {
        return Err(SiteError::auth(format!(
            "profile gate returned HTTP {}",
            status.as_u16()
        )));
    }
    if body.contains(GATE_PASSWORD_PLACEHOLDER) {
        return Err(SiteError::new(
            ErrorCode::Profile,
            "password rejected by the profile gate",
        ));
    }
    Ok(body)
}

/// Parses the unlocked manageprofile page into structured fields.
#[must_use]
pub fn parse_profile(html: &str) -> ProfileInfo {
    let mut info = ProfileInfo::default();
    let text = html_to_text(html);
    if let Some(captures) = identity_regex().captures(&text) {
        info.name = captures.get(1).map(|m| m.as_str().trim().to_owned());
        if let (Some(roll), Some(college)) = (captures.get(2), captures.get(3)) {
            info.login_id = Some(format!("{}@{}", roll.as_str(), college.as_str()));
        }
    }
    apply_detail_lines(&mut info, &text);
    info.recovery_email = parse_email(html);
    info
}

fn apply_detail_lines(info: &mut ProfileInfo, text: &str) {
    let mut in_plans = false;
    let mut in_college = false;
    let mut college_lines: Vec<String> = Vec::new();
    for raw in text.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if apply_prefixed_line(info, raw) {
            continue;
        }
        if raw == "Your College Plan & Access" {
            in_plans = true;
        } else if in_plans {
            if let Some(captures) = PLAN_RE.captures(raw) {
                info.plans
                    .push((captures[1].trim().to_owned(), captures[2].to_owned()));
            } else if raw.starts_with("View the plans") {
                in_plans = false;
            }
        } else if raw == "Additional Details:" {
            in_college = true;
        } else if in_college {
            if let Some(value) = raw.strip_prefix("Mentor:") {
                info.mentor = Some(value.trim().to_owned());
                in_college = false;
            } else if !raw.starts_with("College Telegram") && !raw.starts_with("Check") {
                college_lines.push(raw.to_owned());
            }
        }
    }
    if let Some(first) = college_lines.first() {
        info.college = Some(first.clone());
        if college_lines.len() > 1 {
            info.degree = Some(college_lines[1..].join(" "));
        }
    }
}

fn apply_prefixed_line(info: &mut ProfileInfo, line: &str) -> bool {
    let prefixes: [(&str, &mut Option<String>); 5] = [
        ("Id:", &mut info.user_id),
        ("ResumeId:", &mut info.resume_id),
        ("Regn:", &mut info.registration),
        ("LoginId:", &mut info.login_id),
        ("Valid Till:", &mut info.valid_till),
    ];
    for (prefix, slot) in prefixes {
        if let Some(rest) = line.strip_prefix(prefix) {
            *slot = Some(rest.trim().to_owned());
            return true;
        }
    }
    if line.starts_with("http") {
        info.profile_url = Some(line.to_owned());
        return true;
    }
    false
}

fn parse_email(html: &str) -> Option<String> {
    let matched = EMAIL_NAME_RE
        .captures(html)
        .or_else(|| EMAIL_PH_RE.captures(html))
        .and_then(|captures| captures.get(1))
        .map(|value| value.as_str().to_owned());
    matched.filter(|value| !value.is_empty())
}

/// Parses the public resume page into gender, stats, and certificates.
#[must_use]
pub fn parse_resume(html: &str) -> ResumeInfo {
    let document = parse_html(html);
    let mut info = ResumeInfo::default();
    for id in document.iter_nodes(document.root()) {
        if document.node(id).is_none() {
            continue;
        }
        let classes = document.classes_of(id);
        if classes.contains(&"statistic") {
            parse_statistic(&document, id, &mut info);
        }
        if classes.contains(&"card") {
            if let Some(cert) = parse_certificate(&document, id) {
                info.certificates.push(cert);
            }
        }
    }
    let text = html_to_text(html);
    if text.contains("\nMale\n") || text.trim_end().ends_with("Male") {
        info.gender = Some("Male".to_owned());
    } else if text.contains("\nFemale\n") {
        info.gender = Some("Female".to_owned());
    }
    info
}

fn parse_statistic(document: &HtmlDocument, id: usize, info: &mut ResumeInfo) {
    let value = document.first_where(id, |node| {
        node.tag == "div"
            && node
                .attrs
                .get("class")
                .is_some_and(|class| class.split_whitespace().any(|part| part == "value"))
    });
    let label = document.first_where(id, |node| {
        node.tag == "div"
            && node
                .attrs
                .get("class")
                .is_some_and(|class| class.split_whitespace().any(|part| part == "label"))
    });
    if let (Some(value), Some(label)) = (value, label) {
        info.stats.push((
            document.text_of(label, false),
            document.text_of(value, false),
        ));
    }
}

fn parse_certificate(document: &HtmlDocument, id: usize) -> Option<Certificate> {
    let bold = document.first_where(id, |node| node.tag == "b")?;
    let text = document.text_of(id, false);
    let date = DATE_RE.find(&text).map(|m| m.as_str().to_owned());
    let url = document
        .first_where(id, |node| {
            node.tag == "a"
                && node
                    .attrs
                    .get("href")
                    .is_some_and(|href| href.contains("/cert/"))
        })
        .and_then(|link| document.node(link))
        .and_then(|node| node.attrs.get("href"))
        .cloned();
    Some(Certificate {
        title: document.text_of(bold, false),
        date,
        url,
    })
}

/// Fetches and parses the public resume linked from a profile URL.
pub async fn fetch_resume(
    client: &SiteClient,
    profile_url: Option<&str>,
) -> SiteResult<Option<ResumeInfo>> {
    let Some(profile_url) = profile_url else {
        return Ok(None);
    };
    let Some(url) = parse_profile_url(profile_url) else {
        return Ok(None);
    };
    let Ok(response) = client.get(&url).await else {
        return Ok(None);
    };
    if response.status() != reqwest::StatusCode::OK {
        return Ok(None);
    }
    let Ok(text) = response.text().await else {
        return Ok(None);
    };
    Ok(Some(parse_resume(&text)))
}

fn parse_profile_url(profile_url: &str) -> Option<String> {
    let parsed = url::Url::parse(profile_url).ok()?;
    let parts: Vec<&str> = parsed
        .path_segments()?
        .filter(|segment| !segment.is_empty())
        .collect();
    if parts.len() < 3 || parts[0] != "profile" {
        return None;
    }
    Some(format!(
        "/faces/resume.xhtml?id={}&key={}",
        parts[1], parts[2]
    ))
}

/// Unlocks, parses, and fetches the public resume in one path.
pub async fn load_profile(
    client: &SiteClient,
    password: &str,
) -> SiteResult<(ProfileInfo, Option<ResumeInfo>)> {
    let html = unlock_profile(client, password).await?;
    let info = parse_profile(&html);
    let resume = fetch_resume(client, info.profile_url.as_deref()).await?;
    Ok((info, resume))
}
