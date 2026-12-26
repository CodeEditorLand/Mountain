//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI: window methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: returns true for the `Window.` prefix, the
//!   window helpers `setStatusBarMessage`, `createStatusBarItem` and
//!   `createOutputChannel`, the bare MainThread `getInitialState`/`openUri`
//!   aliases, the `output.create`/`output.replace`/`output.show`/
//!   `output.dispose` output-service methods and the `MainThreadQuickOpenShape`
//!   methods (`createOrUpdate`, `input`, `setError`, `setItems`,
//!   `MainThreadQuickOpenShape.show`/`.dispose`).
//! - `CreateEffect::Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: handles `Window.ShowMessage`, `Window.ShowQuickPick`,
//!   `Window.ShowInputBox`, `Window.ShowOpenDialog` and
//!   `Window.ShowSaveDialog`; returns `None` otherwise.
//! - `Window.GetInitialState` / `getInitialState` answers the ext host's
//!   `MainThreadWindowShape.$getInitialState` from the real main-window state
//!   recorded in `ApplicationState.Workspace.GetWindowState()` as `{ isActive,
//!   isFocused }` (defaults `true`/`true` until
//!   `Binary/Main/AppLifecycle/Close.rs` seeds and updates them from the live
//!   window).
//! - `Window.OpenURI` / `openUri` routes by scheme: external schemes (`http`,
//!   `https`, `mailto`, `ftp`, `tel`, `callto`, `ssh`, `slack`, `teams`,
//!   `zoommtg`, `x-github-client`, `github-windows`, `vsls`, ...) go directly
//!   to `IPC::WindServiceHandlers::Native::NativeHost::Shell::Open::OpenExternal::Fn`
//!   and return its boolean; `file`, `untitled` and other schemes send a
//!   wrapped UI request `{ uri, viewColumn }` on `sky://editor/openDocument`
//!   through `SendUserInterfaceRequest` and return Sky's reply. State machine:
//!   `OpenRequested` -> `Routed(External|Editor)` -> `Opened`/`Resolved`; the
//!   external route creates no pending UI request, and the editor route's
//!   pending entry is removed on emit failure, closed response channel, timeout
//!   or Sky's `ResolveUIRequest`.
//! - `Window.AsExternalURI` (MainThread `$asExternalUri(uri, options)`; the
//!   bare `asExternalUri` generic-request spelling is served by
//!   `Providers::AsExternalURI`): reads the URI from the first positional
//!   argument or the `{uri}` object, parses it and resolves it through
//!   `Providers::AsExternalURI::ResolveWithTunnel`, returning the shared
//!   `Components` object `{scheme, authority, path, query, fragment, uri}`
//!   (the resolved `uri` string is included). When the options carry
//!   `allowTunneling: false`, the parsed URI is returned unchanged and no
//!   tunnel is consulted or opened. A non-empty unparseable URI
//!   falls back to `file:///` like the provider/IPC paths; an absent or empty
//!   URI echoes the raw argument unchanged; a tunnel refusal returns
//!   `Err("asExternalUri: <reason>")`.
//! - `Window.ShowTextDocument` sends a round-trip UI request on
//!   `sky://window/showTextDocument` with `{preserveFocus, uri, viewColumn,
//!   selection?, pinned?}` and returns Sky's reply (the opened document plus
//!   its workbench `editorId` when available). Positional `[uri, options]` and
//!   object `{uri, viewColumn, preserveFocus, selection, pinned, position,
//!   options}` shapes are normalized; the ext-host 0-based `position` maps to
//!   the 1-based `viewColumn` (`-2` = `Beside`, active/absent = `null`). State
//!   machine: `OpenRequested` -> `EditorShown` -> `EditorIDReturned`.
//! - `Window.ShowMessage` with no items emits `sky://notification/show` and
//!   returns `null`; with items it registers a pending request, emits
//!   `sky://ui/show-message-request` with the offered actions in order and the
//!   caller's message options (`detail`, `modal`, `title`, `source`, ...) in
//!   the sibling `MessageOptions` field, and awaits the reply, returning the
//!   selected action's numeric handle/index (its `handle` field when present,
//!   otherwise its position) or `null` when dismissed or unmatched. State
//!   machine: `Requested` -> `OptionsMapped` -> `Shown` ->
//!   `Selected`/`Cancelled`; a dismissed/cancelled message resolves to `null`
//!   (the ext host turns that into `undefined`).
//! - The dialog methods register a pending request, emit the matching `sky://`
//!   channel with `{ nonce, args }` and await the reply; a dropped sender
//!   resolves to `null`.
//! - `output.create` registers the channel through the Sky output emit and
//!   returns the channel id; `output.replace` re-reads the extension host's
//!   backing file and emits `sky://output/replace` (or `clear` for mode 3);
//!   `output.show` and `output.dispose` emit the show/dispose channels.
//! - `MainThreadQuickOpenShape` keeps per-instance state; `$show` sends the
//!   quick-pick request and maps the selected item(s) back to indices, and
//!   `$input` sends the input-box request.
//! - Refuses a method matched by prefix but without an arm by returning `None`
//!   (mechanism: `match`; the dispatcher reports matched-without-handler).
//! - Refuses an emit failure by removing the pending request and returning
//!   `Err(String)` for dialogs or `null` for `Window.ShowMessage` (mechanism:
//!   `match` on the emit `Result`).
//!
//! ## Limits
//!
//! - Does not cover every `Window.*` method; an unlisted method fails in the
//!   dispatcher.
//! - The dialog methods do not time out the wait for the frontend reply.
//! - Does not report `Window.ShowMessage` emit failures to the caller.
//! - `Window.GetInitialState` reads the state recorded by
//!   `Binary/Main/AppLifecycle/Close.rs`; it does not query the Tauri window
//!   itself.
//! - `Window.OpenURI` waits up to 300 s for Sky's `EditorOpenDocument` reply on
//!   the editor route; external schemes bypass Sky and return the
//!   `OpenExternal` result directly.
//! - `Window.AsExternalURI` resolves loopback URIs through the shared
//!   tunnel/remote state only: it opens a tunnel on demand when the tunnel
//!   provider is active, otherwise it leaves a loopback URI unchanged (the same
//!   limit as `ResolveWithTunnel`). `allowTunneling: false` returns the parsed
//!   URI unchanged without consulting or opening a tunnel. The pure
//!   `VSCodeAPI/env/asExternalUri` tile remains a non-tunnel echo compatibility
//!   path.
//! - This router holds no logic; the child routers and one-item leaves own the
//!   predicate, the effect constructor and the helpers.
//!
//! Cohesive mechanism: `Matches::Fn` and `CreateEffect::Fn` form one `Try!`
//! domain arm.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Window method predicate.
#[path = "WindowUI/Matches.rs"]
pub mod Matches;

/// Window effect constructor.
#[path = "WindowUI/CreateEffect.rs"]
pub mod CreateEffect;

/// Output channel helpers.
#[path = "WindowUI/Output.rs"]
pub mod Output;

/// QuickOpen instance helpers.
#[path = "WindowUI/QuickOpen.rs"]
pub mod QuickOpen;

/// Open URI helpers.
#[path = "WindowUI/OpenURI.rs"]
pub mod OpenURI;

/// Show text document helpers.
#[path = "WindowUI/ShowTextDocument.rs"]
pub mod ShowTextDocument;
