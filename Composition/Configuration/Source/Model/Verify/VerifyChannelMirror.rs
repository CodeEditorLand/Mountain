//! # MountainComposition::Model::Verify::VerifyChannelMirror: Verifies the generated `ChannelRouteMap.ts` mirror agrees with Common's

/// Verifies the generated `ChannelRouteMap.ts` mirror agrees with Common's
/// `Route` table (`Alias`, `Predicate`, `Tier`).
///
/// # Errors
///
/// Returns an error naming the mirror when its bytes differ from what
/// `DeriveChannel::Channel::Route` renders.
pub(crate) fn Fn(
	Directives: &mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch_Existing(
		"../Common/Configuration/Source/Workbench/IPC/Channel.rs",
	);

	Directives.Watch_Existing("../Wind/Source/IPC/ChannelRouteMap.ts");

	let LandRoot = ::Runtime::Root::Fn::Fn().map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)?;

	let Artefact = ::DeriveChannel::Channel::Route::Fn(&LandRoot)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	if ::Generator::Codegen::Engine::Emit::Write::Fn(
		&Artefact.Path,
		&Artefact.Text,
		"Maintain Codegen Sync",
		true,
		None,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.to_string().into() })?
	.Changed
	{
		return Err(format!(
			"{}: drifted from Common's Route table; run `Maintain Codegen Sync`",
			Artefact.Path.display()
		)
		.into());
	}

	Ok(())
}

use Compositional::Build::Build::BuildBuild as Build;
