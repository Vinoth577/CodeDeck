use codedeck_http::{PaginatorRequest, paginator_payload};

use crate::ids::paths;
use crate::platform::client::SiteClient;
use crate::platform::forms::{button_payload, find_form_with_field};
use crate::platform::partial::{partial_updates_checked, viewstate_of_partial};
use crate::problems::parse::{level_url, parse_categories, parse_sets, parse_tracks};
use crate::{ErrorCode, SiteError, SiteResult};

/// GET a page with the problems error category.
pub async fn get_html(client: &SiteClient, path: &str, what: &str) -> SiteResult<String> {
    client.get_text(path, what, ErrorCode::Problems).await
}

/// POST a clicked JSF button with the browser-exact filtered payload.
pub async fn post_button(
    client: &SiteClient,
    html: &str,
    button_id: &str,
    fallback_path: &str,
    what: &str,
    code: ErrorCode,
) -> SiteResult<String> {
    let Some(form) = find_form_with_field(html, button_id) else {
        return Err(SiteError::new(
            code,
            format!("{what}: button {button_id} not found on the page"),
        ));
    };
    let target = form
        .action
        .clone()
        .filter(|action| !action.is_empty())
        .unwrap_or_else(|| fallback_path.to_owned());
    let data = button_payload(&form, button_id, code)?;
    client.post_text(&target, &data, what, code).await
}

/// Category-level HTML for a level (level 1 maps to the tutorial catalogue).
pub async fn category_html(client: &SiteClient, level: i32) -> SiteResult<String> {
    crate::problems::models::validate_level(level)?;
    if level == 1 {
        let path = format!("{}?gt=CODETUTOR", paths::GROUP);
        return get_html(client, &path, "level 1 (tutorials)").await;
    }
    let path = level_url(level)?;
    get_html(client, &path, &format!("level {level}")).await
}

/// HTML after opening a category.
pub async fn track_page_html(
    client: &SiteClient,
    level: i32,
    category_index: usize,
) -> SiteResult<String> {
    let html = category_html(client, level).await?;
    tracks_from_html(client, &html, category_index).await
}

/// Posts the chosen category button on an already-fetched categories page.
pub async fn tracks_from_html(
    client: &SiteClient,
    html: &str,
    category_index: usize,
) -> SiteResult<String> {
    let categories = parse_categories(html);
    let category = pick(&categories, category_index, |item| item.index, "category")?;
    post_button(
        client,
        html,
        &category.button_id,
        paths::GROUP,
        &format!("category {category_index}"),
        ErrorCode::Problems,
    )
    .await
}

/// HTML after opening a track.
pub async fn set_page_html(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
) -> SiteResult<String> {
    let html = track_page_html(client, level, category_index).await?;
    sets_from_html(client, &html, track_index).await
}

/// Posts the chosen track button on an already-fetched tracks page.
pub async fn sets_from_html(
    client: &SiteClient,
    html: &str,
    track_index: usize,
) -> SiteResult<String> {
    let tracks = parse_tracks(html);
    let track = pick(&tracks, track_index, |item| item.index, "track")?;
    post_button(
        client,
        html,
        &track.button_id,
        paths::GROUP,
        &format!("track {track_index}"),
        ErrorCode::Problems,
    )
    .await
}

/// HTML of the problem list after opening a set.
pub async fn problem_list_html(
    client: &SiteClient,
    level: i32,
    category_index: usize,
    track_index: usize,
    set_index: usize,
) -> SiteResult<String> {
    let html = set_page_html(client, level, category_index, track_index).await?;
    problems_from_set_html(client, &html, set_index).await
}

/// Posts the chosen set button on an already-fetched sets page.
pub async fn problems_from_set_html(
    client: &SiteClient,
    html: &str,
    set_index: usize,
) -> SiteResult<String> {
    let sets = parse_sets(html);
    let program_set = pick(&sets, set_index, |item| item.index, "set")?;
    post_button(
        client,
        html,
        &program_set.button_id,
        paths::CODE_PROGRAM,
        &format!("set {set_index}"),
        ErrorCode::Problems,
    )
    .await
}

pub(crate) fn pick<'a, T, F>(
    items: &'a [T],
    index: usize,
    field: F,
    kind: &str,
) -> SiteResult<&'a T>
where
    F: Fn(&T) -> usize,
{
    items
        .iter()
        .find(|item| field(item) == index)
        .ok_or_else(|| {
            SiteError::new(
                ErrorCode::Problems,
                format!("{kind} index {index} not found"),
            )
        })
}

/// Request description for one PrimeFaces datagrid page.
pub struct DataGridPage<'a> {
    pub url: &'a str,
    pub table_id: &'a str,
    pub view_state: &'a str,
    pub form_marker: &'a str,
    pub first: usize,
    pub rows: usize,
    pub render: Option<&'a str>,
    pub events: bool,
    pub table_value: bool,
    pub encode_feature: bool,
    pub extra: &'a [(String, String)],
    pub code: ErrorCode,
    pub what: &'a str,
}

/// One PrimeFaces datagrid page request; returns `(table fragment, latest ViewState)`.
pub async fn post_datagrid_page(
    client: &SiteClient,
    page: &DataGridPage<'_>,
) -> SiteResult<(String, String)> {
    let request = PaginatorRequest {
        table_id: page.table_id.to_owned(),
        view_state: page.view_state.to_owned(),
        form_marker: page.form_marker.to_owned(),
        first: Some(page.first),
        rows: Some(page.rows),
        render: page.render.map(str::to_owned),
        events: page.events,
        table_value: page.table_value,
        encode_feature: page.encode_feature,
        extra: page.extra.to_vec(),
    };
    let data = paginator_payload(&request)
        .map_err(|error| SiteError::new(page.code, error.to_string()))?;
    let xml = client
        .post_text(page.url, &data, page.what, page.code)
        .await?;
    let updates = partial_updates_checked(&xml)?;
    let fragment =
        crate::platform::partial::update_value_checked(&updates, page.table_id)?.to_owned();
    let new_view_state = viewstate_of_partial(&xml, page.view_state)?;
    Ok((fragment, new_view_state))
}
