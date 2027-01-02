//! # MountainComposition::Tauri::Asset_Proactor::Entry: session startup, environment opt-in gate and synchronous bridge
//!
//! ## Contract
//!
//! - `Start::Fn`: spawns one asset materialization session on the current Tokio
//!   runtime; `Sink` receives typed transition events in outbox order.
//! - `Gate_Env::Const`: the `LAND_REACTOR_ASSETS` environment switch for the
//!   opt-in asset materialization proactor.
//! - `Requested::Fn`: whether the opt-in proactor is requested
//!   (`LAND_REACTOR_ASSETS` truthy: `1`, `true`, `on`, `yes` or `enabled`).
//! - `Materialize_Sync::Fn`: runs one materialization through a fresh proactor
//!   session on a current-thread runtime for the synchronous build-script/CLI
//!   caller (`Materialize_Static_Application_At::Fn`); returns `None` when
//!   already inside a Tokio runtime or when the runtime cannot be built.
//!
//! ## Limits
//!
//! - `Materialize_Sync` falls back to the synchronous loop on `None`; it never
//!   panics on runtime construction failure.

pub mod Start;

pub mod Gate_Env;

pub mod Requested;

pub mod Materialize_Sync;
