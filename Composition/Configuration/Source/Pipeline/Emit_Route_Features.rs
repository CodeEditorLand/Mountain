//! # MountainComposition::Pipeline::Emit_Route_Features: Emit fallback `Route*` cfgs only when no real route feature is active

/// Emit the fallback route-gate cfgs for an unconfigured direct build.
///
/// Every generated profile and `Maintain Build` pass `FeatureCore`, which
/// implies all five `Route*` capabilities, so the unified core is compiled in
/// every flavor. This fallback only keeps an explicit `--no-default-features`
/// direct `cargo build`/`cargo test` whole when no core or route feature is
/// active: with no `LandPreset` it emits all five gates, and with a
/// `LandPreset` it emits the subset the preset needs. When `FeatureCore` (or
/// any real route feature) is active, this module emits nothing so the Cargo
/// feature set is the single authority.
pub(crate) fn Fn(
	Directives:&mut Build,

	Environment:&bbtree::unsync::BBTreeMap<String, String>,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch_Env("LandPreset");

	if Common::Domain::Route::Gate::Feature_Active() {
		return Ok(());
	}

	let Preset_Name =
		Environment.get("LandPreset").cloned().unwrap_or_default();

	let Preset = match Preset_Name.is_empty() {
		true => None,

		false => Some(Preset_Name.as_str()),
	};

	let Gates = Common::Domain::Route::Gate::Features_Of_Preset(Preset)
		.ok_or_else(|| -> Box<dyn std::error::Error> {
			format!("no route preset `{}` for route features", Preset.unwrap_or_default()).into()
		})?;

	for Feature in Gates {
		Directives.Cfg_Value("feature", Feature);
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

