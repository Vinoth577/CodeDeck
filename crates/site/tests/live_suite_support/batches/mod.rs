//! One module per live batch; each exposes TESTS and run().

use std::sync::OnceLock;

pub mod auth_profile;
pub mod daily;
pub mod leaderboards;
pub mod learn_solved;
pub mod medals;
pub mod mutations;
pub mod programming;
pub mod solver_read;
pub mod stats;

/// Shared path to a known problem discovered through the real nav chain.
#[derive(Clone, Debug)]
pub struct ProblemPath {
    pub level: i32,
    pub category: usize,
    pub track: usize,
    pub set_index: usize,
    pub problem_index: usize,
    pub program_id: Option<u64>,
}

const DISCOVERY_LEVELS: [i32; 5] = [2, 3, 4, 5, 6];

/// Discovers the first usable catalogue programme across levels 2-6.
pub async fn discover_problem(client: &codedeck_site::SiteClient) -> Result<ProblemPath, String> {
    for level in DISCOVERY_LEVELS {
        let categories = codedeck_site::list_categories(client, level)
            .await
            .map_err(|error| format!("level {level} categories: {}", error.message))?;
        for category in categories.iter().take(4) {
            let tracks = codedeck_site::list_tracks(client, level, category.index)
                .await
                .map_err(|error| format!("level {level} tracks: {}", error.message))?;
            for track in tracks.iter().take(4) {
                let sets = codedeck_site::list_sets(client, level, category.index, track.index)
                    .await
                    .map_err(|error| format!("level {level} sets: {}", error.message))?;
                for set in sets.iter().take(4) {
                    let problems = codedeck_site::list_problems(
                        client,
                        level,
                        category.index,
                        track.index,
                        set.index,
                        Some(0),
                    )
                    .await
                    .map_err(|error| format!("level {level} problems: {}", error.message))?;
                    if let Some(first) = problems.first() {
                        return Ok(ProblemPath {
                            level,
                            category: category.index,
                            track: track.index,
                            set_index: set.index,
                            problem_index: first.index,
                            program_id: first.program_id,
                        });
                    }
                }
            }
        }
    }
    Err("no catalogue problems found through levels 2-6".to_owned())
}

pub fn site_err(error: codedeck_site::SiteError) -> String {
    format!("{}: {}", error.code.as_str(), error.message)
}

/// Captcha fallback directory outside the repository, reused across tests.
pub fn captcha_dir() -> &'static str {
    static DIR: OnceLock<String> = OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var("CODDECK_LIVE_CAPTCHA_DIR").unwrap_or_else(|_| {
            std::env::temp_dir()
                .join("codedeck-live-captcha")
                .display()
                .to_string()
        })
    })
    .as_str()
}

/// Captcha options with a temp fallback directory (never writes into the repo).
pub fn captcha_options() -> codedeck_site::CaptchaOptions<'static> {
    codedeck_site::CaptchaOptions {
        captcha_dir: Some(captcha_dir()),
        ..Default::default()
    }
}
