//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews: webview panel table
//!
//! ## Contract
//!
//! - `WebviewState`: holds `ActiveWebviews`, a `BBTreeMap<String,
//!   WebviewStateDTO>` keyed by view id behind `Arc`, plus the `ViewProviders`
//!   and `Serializers` registration tables keyed by view id and view type, and
//!   the `Runtime` table keyed by handle.
//! - `GetAll() -> HashMap<String, WebviewStateDTO>` and `Get(<ID>) ->
//!   Option<WebviewStateDTO>`: clones of the stored panels.
//! - `AddOrUpdate(<ID>, <Webview>) -> ()`, `Remove(<ID>) -> ()`, `Clear() ->
//!   ()`, `Count() -> usize` and `Contains(<ID>) -> bool`: mutate and report
//!   the table.
//! - `RegisterViewProvider(<ViewID>, <Registration>)`,
//!   `UnregisterViewProvider(<ViewID>) -> Option<WebviewProviderRegistration>`,
//!   `GetViewProvider(<ViewID>) -> Option<WebviewProviderRegistration>`,
//!   `ViewProviderCount() -> usize` and the matching `RegisterSerializer` /
//!   `UnregisterSerializer` / `GetSerializer` / `SerializerCount` methods store
//!   and remove webview view-provider and panel-serializer handles.
//! - `WebviewProviderRegistration`: the `Handle`, `Sidecar` and optional
//!   `Options` recorded for one registered view provider or serializer.
//! - `MarkReady(<ID>) -> bool` and `SetHTML(<ID>, <HTML>) -> bool`: apply the
//!   change to the entry under `<ID>` and report whether it was present.
//! - `GetHTML(<ID>) -> Option<String>`: the stored HTML for `<ID>`.
//! - `WebviewRuntime`: per-panel runtime state (`Paused`, `Offline`, `Cluster`,
//!   `CustomProtocols`, `Performance`, and an optional visibility monitor
//!   `AbortHandle`), stored in `Runtime` keyed by handle.
//! - `WebviewPerformance`: create/first-message/last-activity timestamps,
//!   posted/received message counts, HTML bytes, visibility changes, paused
//!   duration and pause-start timestamp.
//! - `GetRuntime`/`SetRuntime`/`RemoveRuntime`/`UpdateRuntime` read and mutate
//!   one runtime entry; `GetClusters` groups active panels by explicit cluster
//!   or by `ExtensionIdentifier::ViewType`; `MigrateRuntime` moves one entry
//!   from an old handle to a new handle.
//! - `MUST` hand out clones: a value from `Get` or `GetAll` is detached from
//!   the stored panel.
//! - Refuses an unknown `<ID>`: `Get` and `GetHTML` return `None`, `MarkReady`
//!   and `SetHTML` return `false` (mechanism: `Option`, `bool`);
//!   `UnregisterViewProvider` and `UnregisterSerializer` return the removed
//!   registration or `None` when it was absent.
//!
//! ## Limits
//!
//! - `MarkReady` and `SetHTML` do not create a missing entry;
//!   `BBTreeMap::update` yields no entry for an unknown id.
//! - `AddOrUpdate` ignores the `Result` from `BBTreeMap::insert`; `Remove` and
//!   `Clear` ignore the removed value.
//! - `GetAll` collects into a `HashMap`, so its iteration order is unspecified.
//! - View-provider and serializer registrations are process-local and are not
//!   persisted; a restart loses them until the extension host re-registers.
//! - Runtime entries are process-local and are not persisted; `GetClusters`
//!   includes active panels only and does not prune stale runtime entries.

pub mod WebviewProviderRegistration;
pub mod WebviewRuntime;
pub mod WebviewPerformance;
pub mod WebviewState;

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO;
use crate::dev_log;
