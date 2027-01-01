//! # LibraryMountain::Environment::Workspace::RemoteAuthority: the host's remote authority and name
//!
//! ## Contract
//!
//! - `Authority::Fn() -> Option<String>`: the full upstream remote authority
//!   the host run connects to, read from the `VSCODE_REMOTE_NAME` process
//!   environment (trimmed; empty or whitespace-only is `None`). The value is
//!   the authority spelling upstream uses: `<name>+<suffix>`
//!   (`ssh-remote+host`, `tunnel+name`) or a direct `<host>:<port>`.
//! - `Name::Fn() -> Option<String>`: the upstream `getRemoteName(authority)`
//!   prefix (the text before the first `+`, or the whole authority when it has
//!   no `+`); `None` when no authority is set. This is the value upstream
//!   `vscode.env.remoteName` exposes; the stock extension host derives both
//!   `remoteName` and `remoteAuthority` from `initData.remote.authority`, so
//!   Mountain only supplies the authority (no Rust reimplementation of `env`).
//! - `MUST` be the one reader of `VSCODE_REMOTE_NAME` in Mountain: the
//!   environment provider, the AsExternalURI tunnel helpers and the extension
//!   host init data read this owner instead of parsing the variable themselves.
//!
//! ## Limits
//!
//! - Reads the process environment only: there is no runtime setter and no
//!   `env.onDidChangeRemoteName` delivery (the env subscription records a
//!   listener handle in `SubscriptionProvider`, bookkeeping only).
//! - Does not resolve or connect to a remote server: the stock workbench
//!   resolver (`$resolveAuthority` plus a remote authority resolver extension)
//!   owns the connection and the `RemoteWeb` route loads its server URL.
//! - Does not choose the variant: remote authority is host metadata, so a route
//!   without a remote extension host still reports it when the operator sets
//!   the variable, matching upstream's local UI extension host (`isRemote:
//!   false`).

/// Reads the remote authority the host run connects to from the environment.
pub mod Authority;

/// Derives the remote name (upstream `getRemoteName`) from the authority.
pub mod Name;
