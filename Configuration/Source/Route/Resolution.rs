//! # LibraryMountain::Route::Resolution: route resolution and validation
//!
//! ## Contract
//!
//! - `From_Pairs::Fn(Values) -> Result<Struct, String>` / `From_Env::Fn()`:
//!   start from `LandRoute` (preset) or `LandProfile` (profile mapping),
//!   default `Sidecar`, then apply `LandShell`, `LandWorkbench`,
//!   `LandExtensionHost`, `LandTransport`, `LandCompile` (comma separated)
//!   overrides; an unknown value refuses with `Invalid_Route: <Field>=<value>:
//!   ...` naming the field.
//! - `Validate::Fn(Route) -> Result<(), String>`: checks the Route-Matrix
//!   invariants and refuses an invalid combination naming the field.
//! - `Resolve::Fn() -> Result<Struct, String>`: `From_Env` + `Validate`.
//! - `Active::Set::Fn(&Struct)` / `Active::Fn() -> Struct`: the published boot
//!   route the unified core's runtime branch predicates read; when no route was
//!   published, `Active::Fn` resolves from the environment and falls back to
//!   the build-time default preset.
//!
//! ## Limits
//!
//! - `From_Env` reads only the `Land*` route keys; tier knobs stay in their own
//!   env surface.
//! - Nothing at this level: declaration file; the children own each step.

pub mod Active;

pub mod From_Env;

pub mod From_Pairs;

pub mod Resolve;

pub mod Tauri_Transport;

pub mod Validate;
