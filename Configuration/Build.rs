//! # Build: Mountain's build script
//!
//! ## Contract
//!
//! - `main()`: run the Maintain-owned Mountain build composition
//!   (`Maintain::Build::Mountain::Fn`) and then `tauri_build::build()` unless
//!   this is a doc build or a Tauri dev run.
//! - `Scripts() -> Result<(), Box<dyn Error>>`: compiles every `.ts`/`.cts`
//!   under `Configuration/Source` with the OXC pipeline into
//!   `OUT_DIR/<relative>.js`, watching each source, so the crate can
//!   `include_str!` the emitted JavaScript through `Script!`. The extension map
//!   and parse are the shared `Syntactic::TypeScript::SourceType::Fn` /
//!   `Syntactic::TypeScript::Parse::Fn` boundary (`.cts` stays TypeScript
//!   CommonJS so a fragment keeps top-level `return`).
//! - Watches the Source module-tree directories and Water tables read by
//!   `Grammar::ModuleTree!` (`Configuration/Source/VSCodeAPI`,
//!   `Configuration/Source/ExtHostRPC`, `Configuration/Source/VSCode`,
//!   `Configuration/Generated/Water/Surfaces.rs`), because a proc macro's
//!   directory reads are invisible to Cargo.
//! - `MUST` keep only the Tauri build hook here; generation and Tauri config
//!   composition live in `Maintain::Build::Mountain` (mechanism: one call).
//! - `MUST` emit `cargo:rerun-if-changed=tauri.conf.json` and a
//!   `cargo:rustc-env=MOUNTAIN_TAURI_CONFIG_HASH=<hash>` of the rewritten
//!   config: `Configure_Tauri` rewrites `tauri.conf.json` during this build
//!   script, and `tauri::generate_context!` reads it at compile time without
//!   Cargo tracking that read. The hash changes whenever the effective config
//!   changes, forcing Cargo to recompile Mountain instead of copying a binary
//!   that embedded the previous `tauri.conf.json` (R24 ordering).
//! - `MUST` emit `cargo:rustc-env=LAND_BUILD_ROUTE=<preset>` from the build's
//!   `LandPreset` env (default `Sidecar`; the legacy `Electron` preset maps to
//!   `Sidecar` so the Tauri app keeps its window) so the packaged app opens the
//!   route it was built for when no `LandRoute`/`LandProfile` env overrides it.
//! - `MUST` skip `tauri_build::build()` when `CARGO_BUILDING_DOCS` is set or
//!   `tauri_build::is_dev()` holds, so resource paths are not validated then.
//!
//! ## Limits
//!
//! - Does not emit generated files or Tauri config itself; `Maintain` owns the
//!   composition (mechanism: `Maintain::Build::Mountain::Fn`).
//! - The config hash uses `std::collections::hash_map::DefaultHasher` (fixed
//!   keys, deterministic within one toolchain) as a change detector, not a
//!   cryptographic digest.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case)]

use std::{
	hash::{Hash as _, Hasher as _},
	path::Path,
};

/// Run the Maintain-owned Mountain composition, then Tauri's build hook.
fn main() -> Result<(), Box<dyn std::error::Error>> {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let IsDev = tauri_build::is_dev();

	// The route the build was configured for is baked into the binary so the
	// packaged app launches that route when no runtime env overrides it. The
	// build driver passes the preset name (`Server`, `Sidecar`, ...); a plain
	// `cargo build` keeps the default route. The legacy `Electron` preset
	// (`Shell=Electron`, `Workbench=Desktop`) expects an external Electron
	// host and skips Mountain's own window; the Tauri app that carries the
	// desktop workbench page runs the `Sidecar` route instead.
	let Preset = std::env::var("LandPreset")
		.ok()
		.map(|Each| Each.trim().to_string())
		.filter(|Each| !Each.is_empty())
		.unwrap_or_else(|| String::from("Sidecar"));

	let BuildRoute = match Preset.as_str() {
		"Electron" => String::from("Sidecar"),

		_ => Preset,
	};

	println!("cargo:rustc-env=LAND_BUILD_ROUTE={BuildRoute}");

	println!("cargo:rerun-if-env-changed=LandPreset");

	// The bundled server entry path the runtime launcher probes comes from
	// the same host record (`Build::Host::Server_Entry`), not a hand-copied
	// constant in the launcher.
	let ServerEntry = Maintain::Build::Host::Server_Entry();

	println!("cargo:rustc-env=LAND_SERVER_ENTRY={ServerEntry}");

	Scripts()?;

	// `Grammar::ModuleTree!` derives the VSCodeAPI, ExtHostRPC and VSCode
	// module trees from these directories and tables at compile time. Cargo
	// does not track a proc macro's directory reads, so watch the trees and
	// data tables for added or removed files.
	for Each in [
		"Configuration/Source/VSCodeAPI",
		"Configuration/Source/ExtHostRPC",
		"Configuration/Source/VSCode",
		"Configuration/Generated/Water/Surfaces.rs",
	] {
		println!("cargo:rerun-if-changed={}", Root.join(Each).display());
	}

	Maintain::Build::Mountain::Fn(Root, IsDev)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// `Configure_Tauri` rewrote `tauri.conf.json` above; make Cargo watch it
	// and recompile Mountain whenever its content changes (proc-macro reads
	// are invisible to Cargo otherwise).
	let Tauri_Config = Root.join("tauri.conf.json");

	if let Ok(Bytes) = std::fs::read(&Tauri_Config) {
		let mut Hasher = std::collections::hash_map::DefaultHasher::new();

		Bytes.hash(&mut Hasher);

		println!(
			"cargo:rustc-env=MOUNTAIN_TAURI_CONFIG_HASH={:016x}",
			Hasher.finish()
		);
	}

	println!("cargo:rerun-if-changed={}", Tauri_Config.display());

	if std::env::var("CARGO_BUILDING_DOCS").is_err() && !IsDev {
		tauri_build::build();
	}

	Ok(())
}

/// Compile every TypeScript script under `Configuration/Source` into
/// `OUT_DIR/<relative>.js`.
///
/// A script is a `.ts`/`.cts` file beside the Rust module that places it
/// (e.g. `Binary/Build/WindowBuild/TauriDiag.ts` beside `WindowBuild.rs`):
/// real code, compiled by OXC to the JavaScript the crate includes through
/// `Script!`. The tree is walked, so adding a script needs no change here.
fn Scripts() -> Result<(), Box<dyn std::error::Error>> {
	use std::path::PathBuf;

	let Source = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("Configuration")
		.join("Source");

	let Target = PathBuf::from(std::env::var("OUT_DIR")?);

	Walk(&Source, &Source, &Target)?;

	Ok(())
}

/// Compile one TypeScript script to JavaScript with the OXC pipeline.
fn Transpile(File:&Path) -> Result<String, Box<dyn std::error::Error>> {
	use oxc_allocator::Allocator;
	use oxc_codegen::{Codegen, CodegenOptions, CommentOptions, LegalComment};
	use oxc_semantic::SemanticBuilder;
	use oxc_span::SourceType;
	use oxc_transformer::{
		EnvOptions,
		Module as OxcModule,
		TransformOptions,
		Transformer,
		TypeScriptOptions,
	};

	let Source = std::fs::read_to_string(File)?;

	let FilePath = File.display().to_string();

	let Allocator = Allocator::default();

	let Kind = Syntactic::TypeScript::SourceType::Fn(File)
		.unwrap_or_else(SourceType::unambiguous);

	let Return =
		Syntactic::TypeScript::Parse::Fn(&Allocator, &Source, Kind);

	if !Return.diagnostics.is_empty() {
		let Messages:Vec<String> =
			Syntactic::TypeScript::Parse::Diagnostics(&Return);

		return Err(format!(
			"Cannot compile {}: parse errors: {}",
			FilePath,
			Messages.join("; ")
		)
		.into());
	}

	let mut Program = Return.program;

	Program.source_type = Kind;

	let Semantic = SemanticBuilder::new().with_enum_eval(true).build(&Program);

	if Semantic.diagnostics.has_errors() {
		let Messages:Vec<String> =
			Semantic.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"Cannot compile {}: semantic errors: {}",
			FilePath,
			Messages.join("; ")
		)
		.into());
	}

	let Scoping = Semantic.semantic.into_scoping();

	let mut Environment =
		EnvOptions::from_target("esnext").map_err(|Cause| {
			format!(
				"Cannot compile {}: unknown target esnext: {Cause}",
				FilePath
			)
		})?;

	Environment.module = OxcModule::Preserve;

	let mut TypeScript = TypeScriptOptions::default();

	TypeScript.only_remove_type_imports = false;

	let Options = TransformOptions {
		env:Environment,

		typescript:TypeScript,

		..TransformOptions::default()
	};

	let Built = Transformer::new(&Allocator, File, &Options)
		.build_with_scoping(Scoping, &mut Program);

	if Built.diagnostics.has_errors() {
		let Messages:Vec<String> =
			Built.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!(
			"Cannot compile {}: transform errors: {}",
			FilePath,
			Messages.join("; ")
		)
		.into());
	}

	Ok(Codegen::new()
		.with_options(CodegenOptions {
			comments:CommentOptions {
				normal:false,

				jsdoc:false,

				annotation:true,

				legal:LegalComment::Inline,
			},

			..CodegenOptions::default()
		})
		.with_source_type(Kind)
		.build(&Program)
		.code)
}

/// Compile every `.ts`/`.cts` under one directory, descending into
/// subdirectories.
fn Walk(
	Root:&Path,

	Dir:&Path,

	Target:&Path,
) -> Result<(), Box<dyn std::error::Error>> {
	for Each in std::fs::read_dir(Dir)? {
		let Each = Each?;

		let Path = Each.path();

		if Path.is_dir() {
			Walk(Root, &Path, Target)?;

			continue;
		}

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		// `.ts` is a module script; `.cts` is a fragment placed inside a
		// function body, where a top-level `return` is valid in CommonJS but
		// rejected in an ECMAScript module.
		if Extension != Some("ts") && Extension != Some("cts") {
			continue;
		}

		let Out = Target.join(Path.strip_prefix(Root)?).with_extension("js");

		if let Some(Parent) = Out.parent() {
			std::fs::create_dir_all(Parent)?;
		}

		println!("cargo:rerun-if-changed={}", Path.display());

		let Code = Transpile(&Path)?;

		std::fs::write(&Out, Code)?;
	}

	Ok(())
}
