//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch: Wind IPC routing table
//!
//! ## Contract
//!
//! - `Invoke::MountainIPCInvoke::Fn::Fn(ApplicationHandle, command, Arguments,
//!   CorrelationID) -> Result<Value, String>`: routes a Wind IPC `method`
//!   string to its subsystem handler, with tier gates forwarding families to
//!   Cocoon and fast paths for high-frequency event acks.
//! - `Invoke::RegisterWindIPCHandlers::Fn(ApplicationHandle) -> Result<(),
//!   String>`: logs registration and returns `Ok(())`; Tauri registers the
//!   command through `invoke_handler!`.
//! - `MUST` admit cancellable requests through `IPC::Cancellation` and submit
//!   the dispatch future to the Echo scheduler.
//! - Refuses a cancelled request with an error string, an unknown command with
//!   `"Unknown IPC command: ..."`, and a registered channel without a dispatch
//!   arm with `"IPC channel registered but unimplemented: ..."` (mechanism:
//!   `Result`, `match`); with `TierIPC` set to `Node` or `NodeDeferred`,
//!   unknown commands forward to Cocoon instead.
//! - `MUST` route the `cocoon:notify`/`cocoon:request` Node bridge,
//!   `extension:*` compatibility aliases, `nativeDialog:*`,
//!   `managedSettings:*`, `dialog:show*`/`showOpenDialog`/`showSaveDialog`
//!   aliases, `workspace:find`/`workspace:findFiles`, `product:*` and the
//!   `extensionGallery:*`/`extensionsGallery:*` gallery families to their
//!   handlers; result-bearing commands return structured values and intentional
//!   null acknowledgements stay typed `Discard::Ack`.
//! - `logger:setLogLevel(level)` applies the workbench `LogLevel` enum to the
//!   Rust `log` filter and also forwards the numeric level to the extension
//!   host as `ExtHostLoggerService$setLogLevel([level] | [level, resource])` so
//!   an extension's `LogOutputChannel.logLevel` / `onDidChangeLogLevel` track
//!   the workbench setting (compiled `mainThreadLogService.js` calls
//!   `ExtHostLogLevelServiceShape.$setLogLevel(logLevel, resource?)`). The
//!   workbench's `setLogLevel` channel call arrives as `[level]` or `[resource,
//!   level]`; both shapes are accepted and a resource-scoped level is forwarded
//!   with its resource. A failed Cocoon send is ignored; the local filter still
//!   applies. The high-frequency short-circuit block also forwards
//!   `Logger_Set_Level` (after applying the same local filter), so every level
//!   change reaches the extension host whether or not it is handled on the fast
//!   path.
//! - `url:registerExternalUriOpener` accepts positional `[opener_id, schemes,
//!   extension_id, options?, label?]` or an object `{ id, schemes, extensionId,
//!   options?, label? }` and writes the unified multi-opener registry
//!   `Feature.MainThread.Services.URIOpeners` (keyed by opener id, `kind:
//!   "externalUriOpener"`, normalized `schemes`, `options`, `priority`, `state:
//!   "Registered"`) while mirroring one legacy scheme row into
//!   `Feature.ExternalURIOpeners`. The ext-host RPC arm
//!   `MainThreadServices::registerUriOpener` writes the same unified entry;
//!   `NativeHost/OpenExternal` evaluates `ExtHostURIOpeners$canOpenUri` over
//!   those candidates before opening.
//! - `sky:editor:tabsChanged` normalizes Sky's tab snapshot and diffs it
//!   against `Feature.MainThread.Editors`: tab changes emit
//!   `$acceptTabOperation` (open/close/update/move per tab, driving ext-host
//!   `onDidChangeTabs`), group-level changes emit `$acceptTabGroupUpdate` for
//!   the changed group only (driving precise `onDidChangeTabGroups`), and a
//!   group-set or order change (or the first snapshot) emits the full
//!   `$acceptTabsChanged` resync. Stable Sky tab ids are kept in the mirror and
//!   reused across moves and updates. Every tab carries Sky's `input`
//!   descriptor (`AnyInputDTO`: text, text diff, text merge, notebook, notebook
//!   diff, custom editor, webview, terminal, interactive, chat or multi-diff,
//!   and `kind: 0` only when the workbench input type is unknown);
//!   `Tab::TabSnapshot` preserves it in the mirror and every `tabDTO` (full
//!   resync and open/close/update/move operations) forwards it so Cocoon maps
//!   it to the matching `TabInputKind`. The tab snapshot diff is the only
//!   mirror writer: the generated MainThread ownership gate refused every
//!   editor/tab/inset wire method (`MountainForward=false`; the stock renderer
//!   owns the wire method), so the refused `closeTab`/`closeGroup`
//!   (`MainThreadEditors`) arms are gone and Mountain emits neither
//!   `sky://editor/tab-close` nor `sky://editor/tab-group-close`.
//!
//! ## Limits
//!
//! - High-frequency commands skip invoke logging and OTLP spans.
//! - Tier routing is descriptor-driven: the generated FeatureCore service-plan
//!   row's `TierGate` plus `Runtime::Capability::Resolve` (runtime env,
//!   selected profile snapshot, registry default) decide whether a family
//!   routes to Node; `Common::IPC::Channel::Route::Tier` owns the
//!   prefix-to-capability mapping.
//! - Cocoon failures during deferred forwarding answer `null` rather than an
//!   error.
//!
//! Cohesive mechanism: `Invoke::MountainIPCInvoke::Fn::Fn` is one dispatch
//! mechanism sharing the routing table and scheduler with
//! `Invoke::ForwardToCocoon`'s `forward_to_cocoon!` macro (imported with
//! `#[macro_use]`), the tier consts,
//! `Tier::Routing::RouteTier::RoutingRouteTier`,
//! `Tier::Routing::RouteTiers::Const`, `Tier::Routing::ResolveRouteTier::Fn`,
//! `Tier::Routing::FamilyRoutesToNode::Fn`, the Sky model-change parsers, the
//! Sky tab mirror helpers, `Invoke::LoggerMessage::Fn` and
//! `Invoke::RegisterWindIPCHandlers::Fn`.
//! `Invoke::MountainIPCInvoke::DispatchRows` holds the high-frequency
//! acknowledgement and the wire dispatch `Trigger!` rows; its `call!` macro is
//! defined inside `DispatchRows::Fn` and expands against that function's local
//! imports.
//! Test harness: `Test` proves `Model::ContentChangedIsDirty::Fn` reports
//! stored dirty state and delta parsing converts 1-based ranges to 0-based;
//! test names stay identities.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Model;

pub mod Tab;

pub mod Tier;

pub mod Invoke;

#[cfg(test)]
mod Test;
