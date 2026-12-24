//! # Providers::AsExternalUri: resolve a MainThread external URI
//!
//! ## Contract
//!
//! - `Resolution::Fn::Fn(<RequestID>, <Params>, <Environment>) ->
//!   Response<GenericResponse>`: reads the URI from the object `uri` field or
//!   the first positional value (MainThread `$asExternalUri(uri, options)`),
//!   renders a `UriComponents` object back to a full URL string (keeping the
//!   `file:` scheme, unlike `Parameters::Uri::Fn` which returns a bare path for
//!   `file` components), parses it as a URL, resolves it through
//!   `Resolution::ResolveWithTunnel::Fn`, and returns a `UriComponents`-shaped
//!   object `{scheme, authority, path, query, fragment, uri}`
//!   (`Resolution::Components::Fn`).
//! - `Resolution::Components::Fn(&Url) -> Value`: the shared reply shape
//!   `{scheme, authority, path, query, fragment, uri}` where `uri` is the
//!   resolved URI string; `Resolution::Fn::Fn`, `Window.AsExternalUri`
//!   (MainThread `$asExternalUri`) and the `env:asExternalUri`/
//!   `env:resolveExternalUri` IPC handler all return it, so the live paths agree
//!   on the resolved authority.
//! - `Resolution::Resolve::Fn(&Url, &MountainEnvironment) -> Result<Url,
//!   String>`: the shared resolver used by `Resolution::Fn::Fn` and
//!   `EnvironmentProvider::AsExternalUri`. It MUST rewrite a loopback URI
//!   through an existing tunnel entry from
//!   `Feature.MainThread.Services.Tunnels` when one matches its local or remote
//!   port, swapping the URI authority to the tunnel's `localAddress` (object
//!   `{host, port}` or a URL/`host:port` string); refuse a loopback URI that
//!   needs a tunnel (`VSCODE_REMOTE_NAME` set, or the tunnel provider is active
//!   / has a remote tunnel service) but has no matching entry with
//!   `TunnelUnavailable:<host>:<port>`; and leave a non-loopback URI or a
//!   non-remote loopback URI unchanged.
//! - `Resolution::ResolveWithTunnel::Fn(&Url, &MountainEnvironment) ->
//!   Result<Url, String>`: `Resolve` first; when it reports
//!   `TunnelUnavailable`, the tunnel provider is active and the URI is loopback,
//!   it opens a tunnel on demand by sending `tunnel.forwardPort`
//!   (`{ tunnelOptions: { remoteAddress: { host, port }, label },
//!   tunnelCreationOptions: {} }`) to the provider's sidecar (`TunnelProvider`
//!   `"provider"` entry's `sidecar`, default `cocoon-main`), records the
//!   returned tunnel descriptor in `Services.Tunnels` and rewrites the URI to
//!   the tunnel's local address. A provider error string, missing `localAddress`
//!   or transport failure returns an explicit error.
//! - `MUST` fall back to `file:///` when the URI does not parse in
//!   `Resolution::Fn::Fn`, matching the `env:asExternalUri` IPC handler
//!   (mechanism: `or_else`).
//! - Refuses an invalid tunnel `localAddress` or a fallback URL parse failure
//!   with `-32000` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `Resolution::Resolve::Fn` only uses tunnel state that already exists; on-
//!   demand opening is available through the async
//!   `Resolution::ResolveWithTunnel::Fn` used by both `Resolution::Fn::Fn` and
//!   `EnvironmentProvider::AsExternalUri`.
//! - Does not map a remote authority to a different external host: the resolved
//!   URI keeps the requested scheme, path, query and fragment and only swaps
//!   its authority to a tunnel's local address.
//! - On-demand opening trusts the extension host's tunnel DTO; it does not wait
//!   for `onDidChangeTunnels` or close the tunnel when the URI is no longer
//!   used.
//! - A bare filesystem path is treated as an invalid URL and becomes `file:///`
//!   (the IPC handler has the same limit).
//! - The `VSCodeAPI/env/asExternalUri` manual tile is a pure echo decision with
//!   no `MountainEnvironment`/tunnel state; it is a non-tunnel compatibility
//!   path and does not call `Resolution::ResolveWithTunnel::Fn`.
//! - The `$asExternalUri` options are not read: `allowTunneling: false` is not
//!   honored, so a loopback URI is still rewritten when a tunnel matches (or
//!   refused when one is needed and the tunnel provider is inactive).

/// Tunnel-state helpers for loopback URIs.
pub mod Tunnel;

/// URI resolution and reply shaping.
pub mod Resolution;

pub use Tunnel::*;

pub use Resolution::*;
