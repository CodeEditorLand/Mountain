//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Grove: Grove registry effects
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for every `grove:*` method.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for a `grove:*` method and returns `None`
//!   otherwise.
//! - The effect delegates to
//!   `IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::Route::Fn`
//!   with the method name and the single `Parameters` value as `Arguments[0]`,
//!   resolving to the `ServiceRegistrationResult` / `ServiceRegistration` JSON;
//!   an unknown `grove:*` command resolves to `Err("Unhandled grove command:
//!   <name>")`.
//! - `MUST` keep this domain arm reachable from the gRPC/Spine path
//!   (`process_cocoon_request` → `Track::SideCarRequest::Fn` →
//!   `CreateEffectForRequest`), which is how Grove's `ServiceRegister` reaches
//!   Mountain.
//! - Refuses a non-`grove:*` method by returning `None` (mechanism:
//!   `Matches::Fn`).
//!
//! ## Limits
//!
//! - Parameters arrive as one JSON value (object or JSON string); the Spine
//!   transport that frames `grove:*` requests is Grove's side.
//! - Does not validate the registration here; `Grove::Contract::Route::Fn` owns
//!   validation.

#[path = "Grove/Matches.rs"]
pub mod Matches;

#[path = "Grove/CreateEffect.rs"]
pub mod CreateEffect;
