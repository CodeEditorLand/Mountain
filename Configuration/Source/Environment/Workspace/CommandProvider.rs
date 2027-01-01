//! # LibraryMountain::Environment::Workspace::CommandProvider: command execution provider
//!
//! ## Contract
//!
//! - `Command::Executor::CommandExecutor` for `MountainEnvironment`: looks a
//!   command id up in the registry and dispatches to a native Rust handler, a
//!   sidecar proxy via Vine (`$ExecuteContributedCommand`, 30 s), or a UI relay
//!   where `Capability/CommandRelay` is composed.
//! - `ExecuteCommand(<ID>, <Argument>) -> Result<Value, Error_Common::Enum>`:
//!   returns the native handler result, the awaited UI result for relay and
//!   typed `AwaitedRenderer` rows, the extension-host result for `ExtHostProxy`
//!   rows, and `Value::Null` only for a typed `Discard` row with a reason.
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
//! - A registry miss looks up the generated dispatch row
//!   (`Command::Registry::Contribution_Command_Of(ID)`): `Native`/`Relay`
//!   routes that this composition did not register refuse with a typed
//!   `CommandExecution`; `AwaitedRenderer` runs through the awaited UI relay
//!   (`CommandRelay::ExecuteAwait`, compiled only under
//!   `Capability/CommandRelay`) and returns the renderer reply verbatim;
//!   `ForwardRenderer` forwards fire-and-forget to Sky's `ICommandService` over
//!   `sky://command/execute`; `ExtHostProxy` activates the contributing
//!   extension (for `Source=Extension` rows) and proxies
//!   `$ExecuteContributedCommand` to Cocoon; `Disabled` refuses with the typed
//!   `Reason`; `Discard` is the only typed no-op and carries a reason. No view,
//!   telemetry, activation-race or prefix allowlist exists in this owner.
//! - An id with no dispatch row is forwarded to the stock renderer through the
//!   awaited UI relay so the stock `CommandsRegistry` returns its real result
//!   or command-not-found error (1:1 stock behavior); without
//!   `Capability/CommandRelay` it refuses with `CommandNotFound`.
//!
//! ## Limits
//!
//! - Does not guarantee delivery to a disconnected sidecar: Vine errors become
//!   `IPCError`.
//! - Extension activation is the awaited `$activateByEvent` `onCommand:<ID>`
//!   request to `cocoon-main`; no `ScannedExtensions` scan is performed.
//! - The relay arm exists only when `Capability/CommandRelay` is composed.
//! - Relay commands wait for Sky's `ResolveUIRequest` reply (up to 300 s); a
//!   missing renderer listener surfaces as `CommandExecution`.
//!
//! Cohesive mechanism: CommandHandler, its Clone impl, the
//! Executor::CommandExecutor impl and the generated dispatch rows share one
//! dispatch path.

pub mod Contract;

pub mod Helpers;

pub mod Types;
