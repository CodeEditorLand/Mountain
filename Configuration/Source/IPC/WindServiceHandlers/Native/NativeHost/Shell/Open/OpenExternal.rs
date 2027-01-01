//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal: opens a URI via opener or OS
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn(RunTime, Arguments) -> Result<Value, String>`: accepts a
//!   URI string or `{uri|url}` object. A URI whose scheme passes the shared
//!   `Common::URI::Scheme::Capability::OpenExternal` policy lists the scheme's
//!   external-URI openers from the unified
//!   `Feature.MainThread.Services.URIOpeners` registry (plus the legacy
//!   `Feature.ExternalURIOpeners` row, deduplicated by opener id), calls
//!   `ExtHostURIOpeners$canOpenUri(id, uri)` for every candidate, and opens
//!   through the best valid opener: a `Preferred` (3) or `Default` (2) priority
//!   wins (`Option` 1 and `None` 0 are never chosen automatically), then
//!   `ExtHostURIOpeners$openUri(id, { resolvedUri, sourceUri, viewColumn })` is
//!   sent as a request or the opener's `targetUri` (http/https/command) is
//!   handed to the platform opener. With no valid opener it falls back to the
//!   platform opener (`open` / `cmd /c start` / Linux `xdg-open`, `gnome-open`,
//!   `kde-open`, `x-www-browser`) and returns `true`.
//! - `MUST` answer `false` for a missing, empty or non-string argument, an
//!   empty scheme, a URI without `:`, or any scheme refused by the shared
//!   `Common::URI::Scheme::Capability::OpenExternal` policy, which covers the
//!   `file` scheme and internal channel/webview schemes (mechanism: early
//!   `Ok(Value::Bool(false))` returns guarded by `match`); these checks run
//!   before any opener is consulted.
//! - Refuses a platform opener failure when `Err` carries the command or stderr
//!   text, and refuses a failed `$openUri` request with the opener id and
//!   transport error (mechanism: `Result` and `M?`).
//! - Records the open attempt in `Feature.MainThread.Services.URIOpenAttempts`
//!   (`CandidateListed -> CanOpenEvaluated -> Opened` / `OpenFailed`) keyed by
//!   URI. The full state machine is `Registered` (opener entry written with
//!   `state: "Registered"`) -> `CandidateListed` -> `CanOpenEvaluated` ->
//!   `Opened`; a failed `$canOpenUri` call excludes that candidate (logged) and
//!   does not fail the whole open.
//! - `MUST` tolerate a failed Cocoon notification for older senders only; the
//!   open path itself uses requests so failures reach the caller.
//!
//! ## Limits
//!
//! - `AllowedSchemes` only classifies known schemes for the log; an unknown
//! - The shared external-open policy admits external-open schemes (`http`,
//!   `https`, `mailto`, `ftp`, `ssh`, ...), product deep links (`vscode`,
//!   `fcd`, `land`, `fiddee`) and custom extension/fallback schemes; `file`,
//!   `untitled`, channel and webview/internal schemes are refused before any
//!   opener is consulted.
//! - On Linux, a handler that spawns but exits non-zero does not record an
//!   error; only spawn failures fail the guard.
//! - There is no quick-pick prompt for several equal-priority `Default`
//!   openers: the first candidate in registration order wins (ties broken by
//!   opener id). A `$canOpenUri` timeout/error is logged and that opener is
//!   skipped; if no opener remains valid the OS default handles the URI.
//! - `URIOpenAttempts` keeps only the latest attempt per URI (in-memory).
//! - A `targetUri` returned by `$canOpenUri` is opened directly by the platform
//!   opener; it is not routed back through other openers.
//! - The `nativeHost:openExternal` / `url:open` channels carry no
//!   source-document URI, so both `$canOpenUri` and `$openUri.sourceUri`
//!   receive the URI being opened.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod URI;

pub mod Opener;

pub mod Attempt;

pub mod Dispatch;
