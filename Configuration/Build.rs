//! # Build: Mountain's build script
//!
//! ## Contract
//!
//! - `main()`: run the Maintain-owned Mountain build composition
//!   (`Maintain::Build::Mountain::Fn`) and then `tauri_build::build()` unless
//!   this is a doc build or a Tauri dev run.
//! - `MUST` keep only the Tauri build hook here; generation and Tauri config
//!   composition live in `Maintain::Build::Mountain` (mechanism: one call).
//! - `MUST` skip `tauri_build::build()` when `CARGO_BUILDING_DOCS` is set or
//!   `tauri_build::is_dev()` holds, so resource paths are not validated then.
//!
//! ## Limits
//!
//! - Does not emit generated files or Tauri config itself; `Maintain` owns the
//!   composition (mechanism: `Maintain::Build::Mountain::Fn`).

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(non_snake_case)]

use std::path::Path;

/// Run the Maintain-owned Mountain composition, then Tauri's build hook.
fn main() -> Result<(), Box<dyn std::error::Error>> {

	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let IsDev = tauri_build::is_dev();

	Maintain::Build::Mountain::Fn(Root, IsDev)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	if std::env::var("CARGO_BUILDING_DOCS").is_err() && !IsDev {
		tauri_build::build();
	}

	Ok(())
}
