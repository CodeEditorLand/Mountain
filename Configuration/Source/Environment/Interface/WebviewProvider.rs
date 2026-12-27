//! # LibraryMountain::Environment::Interface::WebviewProvider: webview provider trait implementation
//!
//! ## Contract
//!
//! - `Webview::Provider::Trait for MountainEnvironment`: delegates
//!   `CreateWebviewPanel`, `DisposeWebviewPanel`, `RevealWebviewPanel`,
//!   `SetWebviewOptions`, `SetWebviewHTML` and `PostMessageToWebview` to the
//!   private `Configuration`, `Lifecycle` and `Messaging` submodules.
//! - `MUST` cache the last HTML per `(extension, view type)` pair in the
//!   bounded process-wide `Cache` submodule so a newly created panel of the
//!   same kind can paint its last content immediately; `SetWebviewHTML`
//!   refreshes the cache and `CreateWebviewPanel` re-serves it.
//! - `MUST` classify the active color theme through the `Theme` submodule and
//!   include the theme kind in the initial webview state; a theme lookup
//!   failure falls back to dark.
//! - `RegisterWebviewViewProvider` and `RegisterWebviewPanelSerializer` store
//!   the provider handle and sidecar in
//!   `ApplicationState.Feature.Webviews.{ViewProviders,Serializers}` (view
//!   providers and serializers also store their options) and emit
//!   `sky://webview/registerView` / `sky://webview/registerSerializer` with the
//!   view id or view type, provider handle and sidecar (plus `options` for
//!   both); a zero `ProviderHandle` is replaced by a freshly minted handle. An
//!   empty view id or view type is refused with `InvalidArgument` and an emit
//!   failure propagates as `IPCError`.
//! - `UnregisterWebviewViewProvider` removes the view provider from
//!   `Feature.Webviews.ViewProviders` and emits `sky://webview/unregisterView`
//!   with the view id and the removed provider handle as
//!   `handle`/`providerHandle` (`null` when no registration was recorded); an
//!   unknown view id is still emitted so the shell can drop a stale resolver.
//! - Registration events also carry `known` (whether a previous registration
//!   was replaced) and `previousHandle`; an unregister of an unknown id emits
//!   `known: false` instead of failing. `UnregisterWebviewPanelSerializer`
//!   applies the same semantics and emits `sky://webview/unregisterSerializer`.
//! - `SetWebviewPaused`/`SetWebviewOffline` update the panel's runtime state
//!   and evaluate the `land:webview-pause`/`land:webview-resume`/
//!   `land:webview-offline` content-script events; `SetWebviewCluster` assigns
//!   an explicit cluster; `GetWebviewRuntime`/`GetWebviewClusters` report the
//!   runtime state and grouping.
//! - `RegisterWebviewCustomProtocol`/`UnregisterWebviewCustomProtocol` update
//!   the panel's navigation allow-list; `Lifecycle` installs an `on_navigation`
//!   policy that allows loopback `http`/`https`, the Tauri schemes and
//!   registered custom schemes only.
//! - `MigrateWebviewSession` moves a panel's last HTML and runtime state from
//!   an old handle to an existing new handle.
//! - `MUST NOT` implement panel/HTML/messaging behaviour in this file; the
//!   registration events above are the only direct emits here. Child errors
//!   propagate as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Panel validation, state, caching, theming and events live in the children;
//!   this file owns registration state/events and the runtime feature surface.
//! - View-provider and serializer registrations are process-local and are not
//!   persisted; a restart loses them until the extension host re-registers.
//!   Unregistering an unknown view id is an idempotent emit, not an error.
//! - Custom protocol registration is navigation-policy state only: Tauri
//!   registers URI-scheme handlers on the app `Builder` before windows exist,
//!   so a panel cannot install a runtime protocol handler here.
//! - `RegisterWebviewCustomProtocol` accepts its opaque `Options` value but
//!   does not validate or store it: the panel's navigation allow-list records
//!   only the scheme, and no caller currently supplies an option schema.
//! - Screenshot/thumbnail capture and its options are explicitly not
//!   implemented: Tauri 2.13's `WebviewWindow` exposes no screenshot API, so no
//!   screenshot option is accepted and `GetWebviewRuntime` reports
//!   activity/visibility counters instead of CPU, memory or pixels.
//! - Offline mode is a provider state plus content-script event; it does not
//!   intercept network requests.
//! - Session migration copies state between handles that already exist; it does
//!   not recreate a disposed panel or serialize state across restarts.
//! - Serializer options are stored as the opaque ext-host `options` value
//!   (`WebviewProviderRegistration.Options`) and emitted on
//!   `sky://webview/registerSerializer` as `options`; they are not validated,
//!   interpreted or persisted across restarts (the registration record is
//!   process-local). The ext-host `$registerSerializer(viewType, options)`
//!   request forwards `options` through the Common trait's `Options` parameter.
//! - The private `WebviewMessageContext` declared here is not used by the trait
//!   impl; `Messaging.rs` declares its own.
//! - `PostMessageToWebview` normalizes a `{ message, buffers | transfer |
//!   arrayBuffers }` wrapper (and base64-encodes a raw byte array) before
//!   emitting the `WebviewMessage` envelope plus canonical `{ handle, message,
//!   buffers }` keys; binary buffers still travel as base64 strings or byte
//!   arrays over the JSON boundary. The reverse direction
//!   (`SetupWebviewMessageListenerImpl`) forwards the webview's base64
//!   `buffers`/`transfer`/`arrayBuffers` list to Cocoon alongside the message.

// Atomic public DTOs (one export per file).
/// Webview lifecycle state enum - `Unloaded`, `Loading`, `Loaded`, `Visible`,
/// `Hidden`, `Disposed`.
pub mod WebviewLifecycleState;

/// Webview message DTO - carries the message identifier, type tag, payload
/// and optional source for `postMessage` IPC.
pub mod WebviewMessage;

// Private submodules - implementation only, accessed through the
// trait impl below.
mod Support;

pub mod Contract;

pub mod Types;
