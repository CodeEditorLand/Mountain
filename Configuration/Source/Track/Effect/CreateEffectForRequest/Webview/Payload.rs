//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview::Payload: webview payload builders
//!
//! ## Contract
//!
//! - `PanelOptionsOf::Fn(&Value, Option<&Value>) -> Map<String, Value>`:
//!   flattens the vanilla panel init-data option groups (`panelOptions`,
//!   `webviewOptions`, `options`) into one `options` object, then overlays an
//!   explicit extra options object.
//! - `PanelCreatePayload::Fn(...) -> Value`: builds the `sky://webview/create`
//!   payload shared by the positional `$webview:create` and
//!   `$createWebviewPanel` arms.
//! - `RevealPayload::Fn(Value, bool, Value) -> Value`: builds the
//!   `sky://webview/reveal` payload shared by `$reveal`, `reveal` and `$show`.
//!
//! ## Limits
//!
//! - Pure value builders; they do not emit or validate events.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Panel option-group flattening.
#[path = "Payload/PanelOptionsOf.rs"]
pub mod PanelOptionsOf;

/// Panel create payload builder.
#[path = "Payload/PanelCreatePayload.rs"]
pub mod PanelCreatePayload;

/// Reveal payload builder.
#[path = "Payload/RevealPayload.rs"]
pub mod RevealPayload;
