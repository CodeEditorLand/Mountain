//! # LibraryMountain::Test::Grove: Grove service registry command tests
//!
//! ## Contract
//!
//! - `Grove_Register_Answers_Service_Registration_Result`:
//!   `grove:registerService` with Grove's `ServiceRegistration` payload answers
//!   `{success, service_id, error, timestamp}` (`success: true`, fresh
//!   `service_id`, `error: null`, `timestamp > 0`); numeric `service_type` and
//!   JSON-string payloads are accepted.
//! - `Grove_Rejects_Malformed_Registration`: a missing/invalid payload or
//!   unknown `service_type` answers `success: false` with an `error` string
//!   (never a silent null).
//! - `Grove_Service_Lifecycle`: register → `getServiceInfo` returns the stored
//!   registration → `updateService` replaces it → `heartbeat` succeeds →
//!   `getAllServices` contains it → `unregisterService` removes it →
//!   `getServiceInfo` falls back to the placeholder → `heartbeat` on the
//!   removed id answers `success: false` with `Unknown service`.
//! - `Grove_Route_Table`: all six `grove:*` commands route to `Some`, an
//!   unknown `grove:*` command returns `None`.
//! - `Grove_Spine_Effect_Domain`: the gRPC/Spine effect domain
//!   (`Track::Effect::CreateEffectForRequest::Grove`) matches every `grove:*`
//!   method, builds an effect for `grove:registerService`, and returns `None`
//!   for non-`grove:*` methods.
//!
//! ## Limits
//!
//! - Exercises the pure `Grove::Contract::Route::Fn` command surface; the Spine transport
//!   that delivers `grove:*` frames is Grove's side.
//! - Uses a unique service name per test; the registry is process-wide.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Grove/Grove.rs"]
pub mod Grove;

#[path = "Grove/Support.rs"]
mod Support;
