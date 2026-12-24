//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Event: webview Sky event emission
//!
//! ## Contract
//!
//! - `EmitWebviewEvent::Fn(&Arc<ApplicationRunTime>, &str, Value)`: emits one
//!   webview Sky event through `IPC::SkyEmit::LogSkyEmit`, logging a warning
//!   and not propagating an emit failure.
//!
//! ## Limits
//!
//! - Does not report emit failures to the caller.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Webview Sky event emitter.
#[path = "Event/EmitWebviewEvent.rs"]
pub mod EmitWebviewEvent;
