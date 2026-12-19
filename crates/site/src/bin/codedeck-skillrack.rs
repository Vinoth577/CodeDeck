//! Non-interactive JSON CLI over the live SkillRack backend.

#[tokio::main]
async fn main() {
    std::process::exit(codedeck_site::cli::run().await);
}
