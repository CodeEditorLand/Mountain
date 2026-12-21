//! # Build: Mountain's build script
//!
//! ## Contract
//!
//! - `main()`: run the Maintain-owned Mountain build composition
//!   (`Maintain::Build::Mountain::Fn`) and then `tauri_build::build()` unless
//!   this is a doc build or a Tauri dev run.
//! - `MUST` keep only the Tauri build hook here; generation and Tauri config
//!   composition live in `Maintain::Build::Mountain` (mechanism: one call).
//! - `MUST` emit `cargo:rerun-if-changed=tauri.conf.json` and a
//!   `cargo:rustc-env=MOUNTAIN_TAURI_CONFIG_HASH=<hash>` of the rewritten
//!   config: `Configure_Tauri` rewrites `tauri.conf.json` during this build
//!   script, and `tauri::generate_context!` reads it at compile time without
//!   Cargo tracking that read. The hash changes whenever the effective config
//!   changes, forcing Cargo to recompile Mountain instead of copying a binary
//!   that embedded the previous `tauri.conf.json` (R24 ordering).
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
