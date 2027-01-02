//! # MountainComposition::Tauri::Asset_Proactor::View: session bounds, counters and immutable published views
//!
//! ## Contract
//!
//! - `Options::Struct`: bounds, lanes and deadline of one asset materialization
//!   session. `Options::Default` is the safe programmatic default,
//!   `Options::Normalized` clamps every bound into its documented range and
//!   `Options::From_Env` overlays the copy-worker bound from
//!   `LAND_ASSET_WORKERS` through the Hosted memory-aware Asset budget.
//! - `Counters::Struct`: lifecycle counters of one session, read into an
//!   immutable snapshot.
//! - `Job_View::Struct`: one live job as seen through
//!   `Handle::Struct::Snapshot` and `Handle::Struct::Subscribe`.
//! - `Snapshot::Struct`: immutable point-in-time view published through the
//!   `Latest` cell.
//!
//! ## Limits
//!
//! - `Options::Normalized` is called once by `Entry::Start::Fn`; the published
//!   view is rebuilt after every state transition and never mutated in place.

pub mod Options;

pub mod Counters;

pub mod Job_View;

pub mod Snapshot;
