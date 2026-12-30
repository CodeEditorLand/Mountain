//! # CreateEffectForRequest::MainThread::Families::MainThreadServices: live service helpers
//!
//! ## Contract
//!
//! - Declares the live service helper leaves: `StartPowerMonitor`,
//!   `NotifyWillShutdown`, `SendInlineCompletionsUnificationState`,
//!   `SendSetWordDefinitions`, `SendSupportsAutomaticNewSymbolNamesTriggerKind`
//!   and `Support`.
//! - `StartPowerMonitor::Fn` starts the OS power monitor at startup;
//!   `NotifyWillShutdown::Fn` sends `ExtHostPower$onWillShutdown()` before
//!   graceful shutdown; the `Send*` leaves send the inline-completions
//!   unification state, word definitions and automatic-new-symbol-names trigger
//!   support notifications; `Support::*` holds the power, URI, MCP,
//!   link-presentation, custom-editor, document-diff and profile-content
//!   helpers used by those senders and by other effect domains.
//! - Every MainThread service wire method (power, tunnel, MCP, speech, timeline,
//!   localization, logger, socket, comment, automation, browser/CDP, extension
//!   lock and URI-opener registrations) was refused by the generated MainThread
//!   ownership gate (`MountainForward=false`, stock renderer owns the wire
//!   method); the refused `Matches`/`CreateEffect` leaves and their EffectClaims
//!   rows were deleted while the state in
//!   `ApplicationState.Feature.MainThread.Services` and the live helpers stay.
//!
//! ## Limits
//!
//! - This router holds no logic; the helper leaves own the power monitor,
//!   shutdown notification and language-feature senders.
//! - The stock renderer owns the MainThread service flow.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Startup hook: begins the OS power monitor before the first extension-host
/// service call.
#[path = "MainThreadServices/StartPowerMonitor.rs"]
pub mod StartPowerMonitor;

/// Sends `ExtHostPower$onWillShutdown()` to the extension host.
#[path = "MainThreadServices/NotifyWillShutdown.rs"]
pub mod NotifyWillShutdown;

/// Sends `ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState`.
#[path = "MainThreadServices/SendInlineCompletionsUnificationState.rs"]
pub mod SendInlineCompletionsUnificationState;

/// Sends `ExtHostLanguageFeatures$setWordDefinitions`.
#[path = "MainThreadServices/SendSetWordDefinitions.rs"]
pub mod SendSetWordDefinitions;

/// Sends `ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`.
#[path = "MainThreadServices/SendSupportsAutomaticNewSymbolNamesTriggerKind.rs"]
pub mod SendSupportsAutomaticNewSymbolNamesTriggerKind;

/// Shared service helpers grouped by concern.
#[path = "MainThreadServices/Support.rs"]
pub mod Support;
