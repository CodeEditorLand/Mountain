//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar: status-bar methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for the `$statusBar:` prefix,
//!   `$setStatusBarMessage` and `$disposeStatusBarMessage`.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `$statusBar:set-message`, `$statusBar:dispose-message`,
//!   `$setStatusBarMessage` and `$disposeStatusBarMessage`; returns `None`
//!   otherwise.
//! - The message arms refuse a missing or empty id (mechanism:
//!   `Require`/`filter` mapped into `Err(String)`).
//! - Status-bar entries are owned by stock renderer `MainThreadStatusBar`;
//!   their former
//!   `$statusBar:set`/`dispose`/`set-entry`/`update`/`dispose-entry` arms were
//!   unreachable behind the generated StockRenderer ownership rows and are
//!   deleted.
//! - `MUST` treat disposal as an explicit request: `$disposeStatusBarMessage`
//!   is a separate matched method, not inferred from the next message.
//! - `Parameters::IDOf::Fn` reads a message id from the named aliases or the
//!   positional/bare shape.
//!
//! ## Limits
//!
//! - Does not claim `setStatusBarText`: the ext host sends it as the
//!   `GenericNotification` notification, which the notification dispatcher
//!   forwards to `SkyEmit::SetStatusBarText`; there is no duplicate effect arm.
//! - Does not validate `text` or optional fields; missing values become empty
//!   strings, `false` or `None`.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.

#[path = "StatusBar/Matches.rs"]
pub mod Matches;

#[path = "StatusBar/CreateEffect.rs"]
pub mod CreateEffect;

#[path = "StatusBar/Parameters.rs"]
pub mod Parameters;
