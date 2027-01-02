//! # LibraryMountain::Environment::Runtime::DebugProvider: debug provider facade
//!
//! ## Contract
//!
//! - `Debug::ContractDebug` for `MountainEnvironment`: the impl delegates
//!   `RegisterDebugConfigurationProvider`,
//!   `RegisterDebugAdapterDescriptorFactory`, `StartDebugging`, `SendCommand`
//!   and `StopDebugging` to the child modules. `StartDebugging` also records
//!   the session metadata in `MainThread.Services.DebugSessions`, focuses the
//!   new session in `Feature.Debug.ActiveDebugSessionID` and fans
//!   `ExtHostDebugService.$acceptDebugSessionActiveChanged` out to the owning
//!   sidecar; `StopDebugging` clears or promotes the focused session and fans
//!   the same notification when the focused session changed.
//! - Defaults are backed by state/registries: `GetDebugSessions` and
//!   `GetActiveDebugSession` read `Feature.Debug` sessions plus the MainThread
//!   name/configuration metadata; `GetActiveStackItem` reads the focused DAP
//!   stack item; `GetActiveDebugConsole` reads the per-session console buffer
//!   for the focused session (falling back to the global `""` console when no
//!   session is focused); `GetBreakpoints`/`AddBreakpoints`/`RemoveBreakpoints`
//!   read and mutate `Feature.Debug.Breakpoints`, emit
//!   `sky://debug/breakpointsChanged` and send `$onDidChangeBreakpoints` to
//!   Cocoon; both deltas carry normalized breakpoint records (preserved `id`,
//!   `type`/`kind`, `uri`, 0-based `line`/`character` and 1-based
//!   `lineNumber`/`column` for source breakpoints, function/data identifying
//!   fields for the other kinds), and `RemoveBreakpoints` emits the stored
//!   record for each removed id (or `{ id }` when the id was not stored)
//!   instead of bare id strings; `RegisterDebugAdapterTrackerFactory` stores in
//!   `MainThread.Services.DebugTrackerFactories` and the two visualization
//!   registrations store in `DebugVisualizers`/`DebugVisualizerTrees`;
//!   `Evaluate` sends a DAP `evaluate` command through `SendCommand` only when
//!   the named session (or its inline adapter handle) exists; `FetchDebugTasks`
//!   returns the stored task definitions;
//!   `ResolveDebugConfiguration`/`ProvideDebugConfigurations` reverse-call
//!   `ExtHostDebugService.$resolveDebugConfiguration`/
//!   `$provideDebugConfigurations` for every provider registered for the debug
//!   type (in registration order), caching the result in
//!   `Feature.Debug.ResolvedConfigurations`/`ProvidedConfigurations`; every
//!   `OnDid*` subscription records its handle through `SubscriptionProvider`.
//! - `MUST` propagate child errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Active-session, stack-item, console-buffer and configuration caches are
//!   process-local and are not persisted across restarts.
//! - `ResolveDebugConfiguration` returns the input configuration unchanged when
//!   no provider or no resolve method is registered, and `None` when the
//!   provider returns null; `ProvideDebugConfigurations` returns cached
//!   configurations or an empty list when no provider is registered.
//! - `Evaluate` refuses an unknown session id; a known session without a live
//!   stdin pipe or inline adapter handle still falls through `SendCommand`'s
//!   legacy reverse-RPC path. On the stdio and inline-adapter paths
//!   `SendCommand` now registers a pending request by DAP `seq` and awaits the
//!   correlated `response` (resolved from the adapter reader tasks and
//!   `ObserveDAPMessage`) for up to 15 s, returning the real DAP response; only
//!   a timeout or an unreadable adapter returns the transport ack.
//! - Spawned/connected adapter reader tasks resolve pending DAP requests and,
//!   when the adapter stream ends, unregister the session, emit
//!   `sky://debug/sessionEnd` and notify the owning sidecar
//!   `$acceptDebugSessionTerminated` (`HandleAdapterExit`).
//! - Stack-item and console state are observed from messages routed through the
//!   `debug.dap-response`/`acceptDAMessage`/`acceptDAError`/`acceptDAExit`
//!   effects and through `ObserveDAPMessage`; the spawned/connected adapter
//!   readers also route every parsed DAP message through `ObserveDAPMessage`
//!   before the next frame, so they share the same stack-item, console and
//!   custom-event fan-out path.
//! - The active-session and custom-event fan-out notifications use the vanilla
//!   `ExtHostDebugService` method names; Cocoon's reverse dispatcher must map
//!   them to the ext-host proxy for delivery.
//! - Native renderer ownership decision: extension-host debug sessions,
//!   breakpoints, adapter descriptors, stack focus and DAP messages are owned
//!   by stock `MainThreadDebugService` / `IDebugService` /
//!   `DebugAdapterManager` on the native renderer path
//!   (`NativeExtensionHostRPC::IsActive()` is true once Wind's native
//!   extension-host port relays a frame). On that path Mountain-native debug
//!   sessions and the parallel Mountain session/breakpoint store are explicitly
//!   unsupported: the `Debug::ContractDebug` boundary answers `StartDebugging`,
//!   `StopDebugging`, `SendCommand`, `Evaluate`,
//!   configuration-provider/adapter-factory registration, tracker/visualizer
//!   registration, `GetBreakpoints`, `AddBreakpoints` and `RemoveBreakpoints`
//!   with a structured `NotImplemented` refusal, active-session/stack/console
//!   reads return `None`, and the Debug-domain Track effects whose wire is a
//!   generated stock-owned `MainThread` row are refused by the OwnerGate in
//!   `CreateEffectForRequest/Debug/CreateEffect.rs`. Non-native shells (no
//!   renderer relay) keep the full Mountain-native fallback (`Debug.Start`,
//!   inline adapters, spawned/connected adapters, breakpoint store, DAP
//!   `sky://debug/*` DOM mirrors) unchanged, so no build variant loses the
//!   fallback functionality. This provider is therefore a fallback only and
//!   never a second owner of the workbench debug model.
//! - `ReactorProviders` classification: every `ExtHostDebugService$*` and
//!   `ExtHostDebug$*` reverse request (configuration resolution, variable
//!   substitution, adapter descriptor, session start/stop, legacy DAP request
//!   and configuration enumeration) goes through `SendDebugRequest::Fn` ->
//!   `ReactorProviders::Protocols::Sidecar_Request` under `ReactorProviders`,
//!   keeping the owning sidecar, timeout, wire and payload. The
//!   `$accept*`/`$onDidChangeBreakpoints` notifications go through
//!   `IPC::Provider::Trait::SendNotificationToSideCar`, which is reactor-backed
//!   under `ReactorBestEffort`, and log non-accepted outcomes. `sky://debug/*`
//!   events are Tauri renderer emits, not Cocoon protocol wires, and stay
//!   direct with explicit error logging.
//! - `FetchDebugTasks` returns every stored task definition; it does not filter
//!   by debug-configuration task references.
//! - `MainThread.Services.DebugTrackerFactories` is bookkeeping only: Mountain
//!   records each `RegisterDebugAdapterTrackerFactory` registration there but
//!   never reads the registry. The compiled extension host keeps its own
//!   tracker-factory list (`ExtHostDebugService._trackerFactories`) and creates
//!   trackers only inside `$startDASession` for inline `implementation`
//!   adapters, which `StartDebugging` already calls for that descriptor type.
//!   Adapters Mountain spawns or connects itself (`executable`, `server`,
//!   `pipeServer`) do not receive tracker callbacks; this matches vanilla VS
//!   Code, where extension trackers attach to the extension-host
//!   `ExtensionHostDebugAdapter` only.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; debug events fan out out-of-band through Cocoon
//!   `ExtHostDebugService` `$accept*` notifications and `sky://debug/*` events.
//!
//! Cohesive mechanism: the Debug::ContractDebug impl delegates to the child
//! modules; splitting the impl would separate one provider surface.

/// Connects to a debug adapter over a Unix pipe or Windows named pipe.
pub mod ConnectPipeServerAdapter;

/// Connects to a debug adapter via a TCP host:port endpoint.
pub mod ConnectServerAdapter;

/// Registers adapter descriptor factories keyed by debug type.
pub mod RegisterDebugAdapterDescriptorFactory;

/// Registers configuration provider callbacks keyed by debug type.
pub mod RegisterDebugConfigurationProvider;

/// Forwards a DAP command to an active debug adapter session.
pub mod SendCommand;

/// Sends one debug provider reverse request through the protocol proactor.
pub mod SendDebugRequest;

/// Spawns a debug adapter as a child process from a configured executable.
pub mod SpawnExecutableAdapter;

/// Initiates a new debug session from a folder URI and configuration.
pub mod StartDebugging;

/// Gracefully disconnects and tears down a running debug session.
pub mod StopDebugging;

pub mod Contract;

pub mod Helpers;

pub mod Methods;

/// Whether the stock renderer's `MainThreadDebugService` owns the native
/// renderer debug path.
///
/// The single ownership signal is `NativeExtensionHostRPC::IsActive()` (set by
/// the existing `cocoon:extensionHostMessage` relay when Wind installed the
/// native extension-host port), the same signal `TerminalProvider` uses. While
/// active, the stock renderer owns debug sessions, breakpoints, adapter
/// descriptors, focus and DAP messages; Mountain-native debug sessions and the
/// parallel Mountain session/breakpoint store are explicitly unsupported.
/// Non-native shells (no renderer relay) keep the full fallback behavior.
pub(crate) fn IsStockDebugOwner() -> bool {
	crate::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::NativeExtensionHostRPC::IsActive()
}

/// Generated descriptor address of the stock-owned debug start row
/// (`MainThreadDebugServiceShape.$startDebugging`, generated from the upstream
/// MainThreadProtocol facts into `Generated/Transport/SurfaceDescriptor.rs`).
const STOCK_DEBUG_DESCRIPTOR_ID: &str =
	"MainThreadProtocol:MainThreadDebugServiceShape.$startDebugging";

/// Admits one Mountain debug fallback operation through the generated
/// `SurfaceDescriptor` owner lookups and the canonical
/// `Common::Surface::Runtime::OwnerGate`. The `NativeExtensionHostRPC` runtime
/// signal (`IsStockDebugOwner`) is the gate input: while the stock renderer
/// owns the native debug path the generated descriptor owner (`Owner_Of` ->
/// `Owner_Gate`) is the only admitted owner and the Mountain fallback is
/// refused; outside that path the fallback is admitted. No local owner-gate
/// table is stored here.
pub(crate) fn AdmitDebugFallback(Feature: &str) -> Result<(), String> {
	if !IsStockDebugOwner() {
		return Ok(());
	}

	let DescriptorOwner =
		crate::Generated_Transport_SurfaceDescriptor::Owner_Of(
			STOCK_DEBUG_DESCRIPTOR_ID,
		)
		.unwrap_or_else(|| "StockRenderer".to_string());

	let Gate = crate::Generated_Transport_SurfaceDescriptor::Owner_Gate(
		&DescriptorOwner,
	);

	Common::Surface::Runtime::OwnerGate::Admit(&Gate, "Mountain").map_err(|Why| {
		format!(
			"{}: Mountain-native debug sessions and the parallel breakpoint/session store are unsupported while stock MainThreadDebugService owns the native renderer debug path ({Why})",

			Feature
		)
	})
}

/// Structured `NotImplemented` refusal for the Mountain-native debug fallback
/// while the stock renderer owns the native debug path.
pub(crate) fn RequireDebugFallback(
	Feature: &str,
) -> Result<(), Error_Common::ErrorCommon> {
	AdmitDebugFallback(Feature).map_err(|Why| {
		Error_Common::ErrorCommon::NotImplemented { FeatureName: Why }
	})
}

use Common::Error::Common as Error_Common;

pub use Helpers::*;
