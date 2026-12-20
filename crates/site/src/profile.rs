use crate::ids::paths;
use crate::platform::client::{GATE_PASSWORD_PLACEHOLDER, SiteClient};
use crate::platform::forms::{find_form_with_field, form_data, form_view_state, set_field};
mod parse;

use crate::{ErrorCode, SiteError, SiteResult};
use parse::parse_profile_url;
pub use parse::{Certificate, ProfileInfo, ResumeInfo, parse_profile, parse_resume};

const PROFILE_PASSWORD_FIELD: &str = "j_id_3i:j_id_3l";

pub async fn unlock_profile(client: &SiteClient, password: &str) -> SiteResult<String> {
    let response = client.get(paths::PROFILE).await.map_err(|error| {
        SiteError::auth(format!("profile page request failed: {}", error.message))
    })?;
    let status = response.status();
    let page = response
        .text()
        .await
        .map_err(|error| SiteError::auth(format!("profile page read failed: {error}")))?;
    if crate::platform::client::is_session_expired(&page) {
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
        .post_form(paths::PROFILE, &data)
        .await
        .map_err(|error| {
            SiteError::auth(format!("profile gate request failed: {}", error.message))
        })?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| SiteError::auth(format!("profile gate read failed: {error}")))?;
    if crate::platform::client::is_session_expired(&body) {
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
    let response = match client.get(&url).await {
        Ok(response) => response,
        Err(error) => {
            eprintln!("warning: resume fetch failed for {url}: {}", error.message);
            return Ok(None);
        }
    };
    if response.status() != reqwest::StatusCode::OK {
        eprintln!(
            "warning: resume fetch for {url} returned HTTP {}",
            response.status().as_u16()
        );
        return Ok(None);
    }
    let text = match response.text().await {
        Ok(text) => text,
        Err(error) => {
            eprintln!("warning: resume read failed for {url}: {error}");
            return Ok(None);
        }
    };
    Ok(Some(parse_resume(&text)))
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
