//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Webview: webview methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for the methods the generated
//!   `EffectClaims` table claims for `Webview`: `$resolveCustomEditor`, the
//!   `$webview:` prefix, the `webview.` prefix, and the MainThread webview
//!   methods (`$createWebviewPanel`, `$disposeWebview`, `$reveal`, `$setTitle`,
//!   `$setIconPath`, `$postMessage`, `$setHtml`, `$setOptions`,
//!   `$registerWebviewViewProvider`, `$unregisterWebviewViewProvider`,
//!   `$setWebviewViewTitle`, `$setWebviewViewDescription`,
//!   `$setWebviewViewBadge`, `$show`, `$registerSerializer`,
//!   `$unregisterSerializer`, `$registerCustomEditorProvider`,
//!   `$unregisterEditorProvider`) and their `$`-stripped wire spellings.
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles the `$webview:`/`webview.` method family, the
//!   MainThread webview methods, `$resolveCustomEditor` and the
//!   `webview.customEditor.*` working-copy family (`create`, `resolve`,
//!   `dispose`, `save`, `saveAs`, `undo`, `redo`, `revert`, `disposeEdits`);
//!   returns `None` otherwise.
//! - The panel arms emit `sky://webview/<suffix>` and return `null`;
//!   `$resolveCustomEditor` normalizes the positional `[viewType, resource,
//!   handle, initData?, position?]` or object `{ viewType, resource, handle,
//!   initData?, position? }` shape and calls the custom-editor provider's
//!   detailed resolve with the supplied `initData`/`position` (defaulting to
//!   the minimal init data and position 0 when absent), returning `null`.
//!   `$registerCustomEditorProvider`/`$unregisterEditorProvider` also
//!   record/remove the view type in `Environment::CustomEditorProvider` before
//!   emitting the Sky capability event; `webview.customEditor.*` calls the
//!   provider's create/resolve/dispose/save/save-as/undo/redo/revert/
//!   dispose-edits methods with the named payload Sky sends and returns their
//!   result. MainThread positional payloads are projected to the named keys Sky
//!   reads (`{ handle, viewType, title, options }`, `{ handle, title }`, `{
//!   handle, message }`, `{ handle, html }`, `{ handle, options }`, `{ viewId,
//!   options }`, `{ viewType, options }`).
//! - `$postMessage` / `postMessage` / `webview.postMessage` forward the
//!   ext-host buffer list (`buffers`, or `transfer`/`arrayBuffers`; base64
//!   strings, or positional arguments after the handle and message) on
//!   `sky://webview/post-message` as `{ handle, message, buffers }` (a named
//!   `webview.postMessage` payload passes through unchanged), so Sky can revive
//!   the binary payload; an absent positional buffer list is emitted as `[]`
//!   (never a synthesized buffer).
//! - `webview.registerView` / `webview.unregisterView`,
//!   `$registerWebviewViewProvider` / `$unregisterWebviewViewProvider` and
//!   `$registerSerializer` call the `Webview::Provider::Trait` defaults, so the
//!   provider handle and sidecar are stored in `Feature.Webviews` and the
//!   channel is emitted by the provider; `$registerSerializer` also forwards
//!   the ext-host `options` value (named `options` or positional index 1) as
//!   the trait's `Options` argument. `$unregisterSerializer` calls
//!   `UnregisterWebviewPanelSerializer`, which drops the stored serializer and
//!   emits `sky://webview/unregisterSerializer` with `{ known, providerHandle,
//!   viewType }`.
//! - Declares the `Webview` children `Matches`, `CreateEffect`, `Params`,
//!   `Payload` and `Event`; this router holds no executable definition.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an empty resource URI, an invalid URI or an empty webview handle
//!   in `$resolveCustomEditor` by returning `Err(String)` (mechanism: early
//!   `return Err` and `Url::parse`).
//!
//! ## Limits
//!
//! - Does not cover every method under the claimed prefixes; an unlisted
//!   `$webview:*` or `webview.*` method fails in the dispatcher.
//! - Does not report `LogSkyEmit` failures to the caller for the panel arms
//!   that emit directly (they log a warning and return `null`); the
//!   provider-backed registration arms propagate the provider error as
//!   `Err(String)`.
//! - Does not validate `view_type` in `$resolveCustomEditor`.
//! - Does not base64-encode `ArrayBuffer` values itself: the caller (Cocoon's
//!   `Relay.EncodeWebviewPostMessage`) must send base64 strings or byte arrays
//!   in `buffers`; `ArrayBuffer` values do not survive the JSON boundary.
//! - Does not interpret `Parameters` beyond object passthrough, first object
//!   argument, or a synthesized `{ method, handle, args, ... }` payload.
//! - Nothing at this level beyond module declarations: `Matches` owns the
//!   predicate, `CreateEffect` owns the effect match, `Params` owns the
//!   parameter readers, `Payload` owns the payload builders and `Event` owns
//!   the Sky event emitter.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Webview method predicate (`Matches::Fn`).
#[path = "Webview/Matches.rs"]
pub mod Matches;

/// Webview effect constructor (`CreateEffect::Fn`).
#[path = "Webview/CreateEffect.rs"]
pub mod CreateEffect;

/// Webview parameter readers.
#[path = "Webview/Params.rs"]
pub mod Params;

/// Webview payload builders.
#[path = "Webview/Payload.rs"]
pub mod Payload;

/// Webview Sky event emitter.
#[path = "Webview/Event.rs"]
pub mod Event;
