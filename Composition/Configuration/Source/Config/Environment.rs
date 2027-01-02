//! # MountainComposition::Config::Environment: Emits the resolved environment rows as build directives and writes the OUT_DIR snapshot table

/// Emits the resolved environment rows as build directives and writes the
/// `OUT_DIR/EnvironmentSnapshot.rs` data table (`ALL`) that `LandFixTier`
/// includes and binds through `Hosted::Environment::Baked::Snapshot`.
///
/// # Errors
///
/// Returns an error when the generated snapshot cannot be written.
pub(crate) fn Fn(
	Directives: &mut Build,

	Environment: &bbtree::unsync::BBTreeMap<String, String>,

	Discovered: &BBTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
	let Text = Compositional::Environment::Prewarm::Prewarm::Fn(
		Directives,
		Environment,
		Discovered,
	);

	let Out_Directory = Hosted::Environment::Typed::ReadOutDirectory()
		.ok_or(std::env::VarError::NotPresent)?;

	let At = PathBuf::from(Out_Directory).join("EnvironmentSnapshot.rs");

	Eliminate::Stage::Emit::Write(&At, &Text, "Mountain Build")
		.map(|_| ())
		.map_err(|Each| -> Box<dyn std::error::Error> {
			Each.to_string().into()
		})
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeSet;
use Compositional::Build::Build::BuildBuild as Build;
