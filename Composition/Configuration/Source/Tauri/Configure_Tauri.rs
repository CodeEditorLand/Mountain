//! # MountainComposition::Tauri::Configure_Tauri: Materialize the embedded frontend
//!
//! ## Contract
//!
//! - `Fn(<Directives>, <Environment>, <IsDev>) -> Result<(), Box<dyn
//!   std::error::Error>>`: on a non-dev build, materializes the private
//!   embedded frontend (`Element/Mountain/Target/frontend`) from the Sky and
//!   Rest trees. It never rewrites the tracked
//!   `Element/Mountain/tauri.conf.json`.
//! - `MUST NOT` rewrite `tauri.conf.json`: Rest's fact snapshot digests it as a
//!   side-pass input (`Rest::Fact::Manifest::Inputs`), and
//!   `Maintain.Codegen.Identity` owns its `version` splice from the product
//!   version (`Element/Sky/Public/product.json`). Rewriting it to the Cargo
//!   package version here invalidated the Rest fact input digest on every
//!   Mountain build.
//! - The effective build shape and product version travel in the CLI `--config`
//!   override (`Build::Driver::CLI::Stage::TauriConfigOverride`), so the
//!   tracked config stays the authored base.
//! - Refuses a failed materialization (mechanism: `Result` propagated from
//!   `Materialize_Static_Application_At`).
//!
//! ## Limits
//!
//! - Does not parse, validate or write the Tauri configuration.
//! - Does nothing in dev runs (`tauri_build::is_dev()`).

/// Materialize the embedded frontend for a non-dev build and leave the tracked
/// Tauri configuration untouched.
///
/// # Errors
///
/// Returns an error when the static application tree cannot be materialized.
pub(crate) fn Fn(
	_Directives: &mut Build,

	_Environment: &bbtree::unsync::BBTreeMap<String, String>,

	IsDev: bool,
) -> Result<(), Box<dyn std::error::Error>> {
	if IsDev {
		return Ok(());
	}

	// R23/R24: make sure the embedded frontendDist carries the workbench tree
	// before Mountain compiles, even when Sky's CopyVSCodeAssets did not run
	// (clean Sky/Target or a build that skipped beforeBuildCommand).
	Materialize_Static_Application_At(std::path::Path::new("."))?;

	Ok(())
}

use Compositional::Build::Build::BuildBuild as Build;

use crate::Tauri::Materialize_Static_Application_At::Fn as Materialize_Static_Application_At;
