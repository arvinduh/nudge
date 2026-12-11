//! `nudge update`: replaces the running binary with the latest GitHub release.
//!
//! The `self_update` crate does the work: it downloads into the system temp
//! directory, checks GitHub's digest and swaps the binary in place.

use self_update;

use crate::cli;

/// Arguments for `nudge update`.
#[derive(clap::Args)]
pub struct UpdateArgs {}

impl UpdateArgs {
  /// Installs the latest release unless this is already it.
  #[expect(
    clippy::unused_self,
    reason = "every command runs as `Args::run(self)`"
  )]
  pub fn run(self) -> Result<cli::Output, cli::Error> {
    // `repository` in Cargo.toml is the one place that names the repo.
    let repository = env!("CARGO_PKG_REPOSITORY");
    let mut parts = repository.trim_end_matches('/').rsplit('/');
    let repo = parts.next().unwrap_or_default();
    let owner = parts.next().unwrap_or_default();
    // Each dist release also holds a `.sha256` file per archive, whose name
    // contains the target too, so match the archive's name exactly.
    let archive = format!(
      "{}-{}.tar.gz",
      env!("CARGO_PKG_NAME"),
      self_update::get_target()
    );
    let status = self_update::backends::github::Update::configure()
      .repo_owner(owner)
      .repo_name(repo)
      .bin_name(env!("CARGO_BIN_NAME"))
      .bin_path_in_archive(format!(
        "{}-{{{{ target }}}}/{{{{ bin }}}}",
        env!("CARGO_PKG_NAME")
      ))
      .current_version(env!("CARGO_PKG_VERSION"))
      .asset_matcher(move |assets| {
        assets.iter().find(|asset| asset.name() == archive).cloned()
      })
      .no_confirm(true)
      .show_output(false)
      .show_download_progress(false)
      .build()?
      .update()?;
    let version = status.version();
    let message = if matches!(status, self_update::VersionStatus::Updated(_)) {
      format!("updated {} to {version}", nudge::NAME)
    } else {
      format!("{} {version} is the latest release", nudge::NAME)
    };
    Ok(cli::Output::stdout(message))
  }
}
