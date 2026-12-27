//! # LibraryMountain::Environment::Workspace::CommandProvider: command execution provider
//!
//! ## Contract
//!
//! - `Command::Executor::Trait` for `MountainEnvironment`: looks a command id
//!   up in the registry and dispatches to a native Rust handler, a sidecar
//!   proxy via Vine (`$ExecuteContributedCommand`, 30 s), or a UI relay where
//!   `Capability/CommandRelay` is composed.
//! - `ExecuteCommand(<ID>, <Argument>) -> Result<Value, Error_Common::Enum>`:
//!   returns the native handler result, the awaited UI result for relay
//!   commands, or `Value::Null` for recognized no-op commands.
//! - Relay commands are dispatched through `CommandRelay::ExecuteAwait`, which
//!   emits `sky://command/execute` with a `RequestIdentifier` and awaits the
//!   matching `ResolveUIRequest` reply; arguments are normalized into the
//!   positional array Sky's `ICommandService.executeCommand` expects.
//! - `ExecuteCommand(<ID>, <Argument>)` accepts either the legacy single-value
//!   argument or a positional argument array (the IPC/MainThread shapes); the
//!   full array reaches the relay and sidecar proxy, a multi-argument array
//!   reaches a native handler intact, and a one-element array is unwrapped to
//!   its element so single-argument native handlers keep their scalar shape.
//!   Parameter validation inspects the first array element.
//! - `MUST` treat view-action auto-commands, workbench-internal no-ops and
//!   activation-race commands as silent no-ops.
//! - Void workbench commands not registered natively are forwarded
//!   fire-and-forget to Sky's `ICommandService` over `sky://command/execute`:
//!   the `workbench.*` / `editor.action.*` /
//!   `vscode.{diff,preview,openFolder}` prefixes plus `_setContext`.
//! - Result-returning renderer API commands (`_execute*`,
//!   `_provideDocument[Range]SemanticTokens[Legend]`,
//!   `_resolveNotebookContentProvider`, `_listExtensionPromptFiles`,
//!   `_revealTestInExplorer`, `testing.startContinuousRunFromExtension`,
//!   `testing.stopContinuousRunFromExtension` and `inlineChat.start`) are
//!   routed through the awaited UI relay
//!   (`CommandRelay::ExecuteAwait`, compiled only under
//!   `Capability/CommandRelay`) and return the renderer's reply verbatim
//!   instead of a fire-and-forget `null`.
//! - `MUST` retry once after lazy activation: send `$activateByEvent`
//!   `onCommand:<ID>` to `cocoon-main`, yield 20 ms, then re-read the registry.
//! - Refuses unknown command ids when no no-op fallback or contributing
//!   extension applies (mechanism: `Result` returning `CommandNotFound`).
//!
//! ## Limits
//!
//! - Does not guarantee delivery to a disconnected sidecar: Vine errors become
//!   `IPCError`.
//! - Lazy activation scans the cached `ScannedExtensions` registry; no IPC is
//!   performed to discover the contributing extension.
//! - The relay arm exists only when `Capability/CommandRelay` is composed.
//! - Relay commands wait for Sky's `ResolveUIRequest` reply (up to 300 s); a
//!   missing renderer listener surfaces as `CommandExecution`.
//! - `LookupCommandContributingExtension` lives here because only this entry
//!   reads it.
//!
//! Cohesive mechanism: CommandHandler, its Clone impl, the Executor::Trait
//! impl and LookupCommandContributingExtension share one dispatch path.

pub mod Contract;

pub mod Helpers;

pub mod Types;
