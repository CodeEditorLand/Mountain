//! # MountainComposition::Tauri: Tauri configuration handoff
//!
//! ## Contract
//!
//! - `Configure_Tauri(<Directives>, <Environment>, <IsDev>) -> Result<(),
//!   Box<dyn std::error::Error>>`: materializes the embedded frontend
//!   (`Element/Mountain/Target/frontend`) from the Sky and Rest trees and
//!   leaves the authored `tauri.conf.json` untouched.
//! - `Materialize_Static_Application_At(<Base>)`: ensures
//!   `Element/Mountain/Target/frontend` carries the embedded workbench tree
//!   (`Static/Application/{vs,extensions,extensions.manifest.json,node_modules.
//!   asar,product.json}`, `Static/node_modules` and the Worker runtime) as real
//!   files copied from the Sky and Rest trees before Mountain compiles, so the
//!   embedded `frontendDist` (`Target/frontend`) serves `/Static/Application/*`
//!   and `/Static/node_modules/*` instead of falling back to `index.html`. No
//!   symlinks: the bundle is self-contained and a link into another Element's
//!   `Target` would dangle when that tree is cleaned. Skips when `Sky/Target`
//!   does not exist; refuses when the Rest tree is missing `out/vs` (names the
//!   Rest server producer).
//! - `Ensure_Extensions_Manifest()`: panics when no Tauri `Host_Entry` places
//!   `extensions.manifest.json` or when that file is missing.
//! - `MUST` leave the authored `tauri.conf.json` byte-stable across builds: it
//!   is a Rest fact snapshot input (`Rest::Fact::Manifest::Inputs`) and
//!   `Maintain.Codegen.Identity` owns its `version` splice from the product
//!   version, while the CLI `--config` override
//!   (`Build::Driver::CLI::Stage::TauriConfigOverride`) carries the effective
//!   build shape and version. A build-time rewrite to the Cargo package version
//!   invalidated the Rest fact input digest on every Mountain build.
//! - Refuses a missing manifest before `tauri_build::build()` validates
//!   resource paths (mechanism: `panic!`).
//!
//! ## Limits
//!
//! - Does nothing in dev runs (`tauri_build::is_dev()`).
//! - Does not parse, validate or write the tracked Tauri configuration.
//! - Does not verify that resource source files exist.
//! - Does not select `tauri.conf.prod.json`: the tracked `tauri.conf.json` is
//!   the base config and the per-host `--config` override carries the effective
//!   release and dev shape.

pub mod Configure_Tauri;

pub mod Materialize_Static_Application_At;

pub mod Asset_Plan;

#[cfg(feature = "Reactor")]
pub mod Asset_Proactor;

pub mod Prepare_Frontend;

pub mod Copy_Or_Replace;

pub mod Ensure_Extensions_Manifest;

pub mod Embedded_Assets;

pub mod Clear_Resource_Destination;
