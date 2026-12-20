//! SkillRack transport, session and local persistence primitives.
//!
//! This layer must not depend on the feature modules (problems, solver,
//! stats, leaderboards, medals, profile, daily); a test enforces it.

pub mod client;
pub mod config;
pub mod credentials;
pub mod forms;
pub mod partial;
pub mod session;
pub mod time;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    fn sources(directory: &Path, found: &mut Vec<std::path::PathBuf>) {
        for entry in fs::read_dir(directory).expect("read platform directory") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                sources(&path, found);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                found.push(path);
            }
        }
    }

    #[test]
    fn platform_does_not_depend_on_feature_modules() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/platform");
        let mut files = Vec::new();
        sources(&root, &mut files);
        assert!(!files.is_empty());
        let forbidden = [
            "problems",
            "solver",
            "stats",
            "leaderboards",
            "medals",
            "profile",
            "daily",
        ];
        for path in files {
            let text = fs::read_to_string(&path).expect("read source");
            for name in forbidden {
                let needle = format!("crate::{name}");
                assert!(
                    !text.contains(&needle),
                    "{} must not import {needle}",
                    path.display()
                );
            }
        }
    }
}
