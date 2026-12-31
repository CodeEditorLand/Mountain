//! # MountainComposition::Tauri::Materialize_Static_Application_At: Materialize the private frontend (`Target/frontend`) from `Sky/Target` and

/// Materialize the private frontend (`Target/frontend`) from `Sky/Target` and
/// the Rest tree.
///
/// Embedded `frontendDist` (`Target/frontend`) serves `/Static/Application/*`
/// from the embedded asset map; `Contents/Resources/Static/Application` alone
/// is never read by `tauri://localhost`. Both the `Tauri` and `Tauri-Embed`
/// hosts embed `Target/frontend`, so the localhost plugin and the asset
/// protocol read the same map. The directory is a private copy of the Astro
/// output (`../Sky/Target` minus `Static`) plus the Rest tree's
/// `Static/Application/{vs,extensions,extensions.manifest.json,node_modules.
/// asar,product.json}`, `Static/{node_modules,node_modules.asar,extensions,
/// extensions.manifest.json}` and the Worker runtime, copied as real files.
/// Runs inside the Mountain build script before compile, so `Target/frontend`
/// exists before Mountain compiles; a concurrent Sky rebuild (Astro wipes
/// `../Sky/Target`) cannot remove the files `tauri-codegen` embeds during the
/// compile.
///
/// # Errors
///
/// Returns an error when the Rest tree is missing `out/vs` (run `Rest server`)
/// or when a file cannot be copied.
///
/// # Opt-in proactor
///
/// When this build has the `Reactor` Cargo feature and `LAND_REACTOR_ASSETS`
/// is truthy, the same plan/copy/embed stages run through
/// `Asset_Proactor::Materialize_Sync` (a current-thread proactor session).
/// Inside an existing Tokio runtime, or when the runtime cannot be built, the
/// synchronous loop below runs instead. With the feature or the env gate off
/// (the build-script default) the synchronous loop runs unchanged.
/// The synchronous loop records one `Maintain.Asset` `Hosted::Stage` row with
/// wall, CPU and peak working set for the Asset workload; telemetry is
/// best-effort observation and never changes the returned result.
pub(crate) fn Fn(
	Base:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	#[cfg(feature = "Reactor")]
	{
		if super::Asset_Proactor::Requested() {
			if let Some(Outcome) = super::Asset_Proactor::Materialize_Sync(Base)
			{
				return Outcome;
			}
		}
	}

	Fn_Sync(Base)
}

/// The synchronous materialization loop shared by the build script and the
/// CLI default path. It reads the one `Asset_Plan` (which applies the host
/// gate, the `Sky/Target` presence gate and the Rest `out/vs` refusal, then
/// expands `Sources` into sorted per-file rows), copies each file through the
/// shared atomic/incremental `Asset_Plan::Copy_File`, and finishes with
/// `Embedded_Assets` (prune stale files, validate expected destinations,
/// write the manifest).
fn Fn_Sync(Base:&std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
	let (Outcome, Measured) = Hosted::Stage::Measure(|| Fn_Sync_Inner(Base));

	let Detail = match &Outcome {
		Ok(()) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
		},

		Err(_) => {
			Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false)
		},
	};

	let _ = ::Generator::Stage::Record(
		"Maintain.Asset",
		"Element/Mountain/Composition/Configuration/Source/Tauri/Materialize_Static_Application_At.rs",
		Measured,
		Detail,
	);

	Outcome
}

fn Fn_Sync_Inner(
	Base:&std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
	// `Base` is `Element/Mountain`: the build script passes `.` (its cwd), and
	// the CLI passes the absolute directory before Tauri validates
	// `frontendDist`. Paths are built from `Base` so both callers agree.
	//
	// One plan owns every source tree materialized into `Target/frontend`
	// (Astro page shell, Rest `Static/Application/*`, the Rest `Static/*`
	// aliases and the Worker runtime). `Embedded_Assets` validates and prunes
	// against this same plan, so a new source cannot be copied without being
	// checked. Copies are incremental: an unchanged file keeps its mtime, and
	// a stale file that no current source produces is pruned by
	// `Embedded_Assets` at the end instead of wiping and recopying the tree.
	let Ready = match super::Asset_Plan::Plan::Of(Base)
		.map_err(|Why| -> Box<dyn std::error::Error> { Why.into() })?
	{
		super::Asset_Plan::Plan::Skipped(_) => return Ok(()),

		super::Asset_Plan::Plan::Ready(Ready) => Ready,
	};

	std::fs::create_dir_all(&Ready.Target)?;

	for File in &Ready.Files {
		let Dest = Ready.Target.join(&File.Destination);

		super::Asset_Plan::Copy_File(&File.Source, &Dest, &Ready.Target)?;
	}

	// The tree is now a mirror of the current sources: prune stale assets from
	// earlier builds, verify every expected destination landed, and emit the
	// static asset manifest (`Target/asset-manifest.json`) beside it.
	super::Embedded_Assets::Fn(Base)?;

	Ok(())
}

/// The one plan of every source tree materialized into `Target/frontend`.
///
/// Returns `(source, destination relative to Target/frontend)` pairs. `Base`
/// is `Element/Mountain`. Both materialization and `Embedded_Assets`'s
/// expected-destination set read the one typed source-root table owned by
/// `Common::Bundle::ResourceTable::Collect::Frontend_Sources`, so they cannot
/// drift and no hand copy list lives in Maintain.
pub(crate) fn Sources(
	Base:&std::path::Path,
) -> Vec<(std::path::PathBuf, String)> {
	Common::Bundle::ResourceTable::Collect::Frontend_Sources(Base)
}

use std::{
	fs::read_to_string,
	path::{Path, PathBuf},
};

use serde::Serialize;
use serde_json::Value;
use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Materialize_Static_Application_At;
use crate::{
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Copy_Or_Replace::Fn as Copy_Or_Replace,
		Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest,
		Prepare_Frontend::Fn as Prepare_Frontend,
	},
};
