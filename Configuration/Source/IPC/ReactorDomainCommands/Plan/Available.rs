//! # LibraryMountain::IPC::ReactorDomainCommands::Plan::Available: registered native capabilities
//!
//! ## Contract
//!
//! - `Fn()` returns a `CapabilitySet` holding the capability id of every
//!   compiled descriptor row whose native implementation is registered in
//!   `Runtime::Execute`.
//!
//! ## Limits
//!
//! - Under `ReactorDomainCommands` all 161 descriptor rows are registered, so
//!   the set holds the 34 runtime-free capability ids
//!   (`configuration.onDidChange`, `environment.get`, `search.clearCache`,
//!   `search.onDidChangeResult`, `storage.close`, `storage.logStorage`,
//!   `storage.onDidChangeItems`, `workspaces.getRecentlyOpened`,
//!   `window.getActiveWindowCount`, the six `process.*` ids and the eleven
//!   detached `localPty.*` ids, plus `debug.asDebugSourceUri`,
//!   `localPty.acceptDetachInstanceReply`, `localPty.clearBuffer`,
//!   `localPty.getWslPath`, `localPty.requestDetachInstance`,
//!   `localPty.setNextCommandId`, `localPty.setParentWindow` and
//!   `localPty.setUnicodeVersion`) plus the runtime-dependent configuration,
//!   storage, workspace (including the lifecycle/recently-opened mutations),
//!   search, `localPty.*` (including the wave-9 relay rows), `terminal.*`,
//!   `commands.*`, `debug.*`, `decorations.*`, `keybinding.*`, `scm.*`,
//!   `themes.*`, `workingCopy.*`, `git.*` and `tasks.*` capability ids and the
//!   application-handle-only `output.*`, `notification.*`, `progress.*` and
//!   `window.setTitle` capability ids. Tests remove ids from a clone of this
//!   set to simulate a missing implementation.
//! - Registration is compile-time availability only. Rows whose descriptor
//!   `context` need is `Runtime`, `ApplicationHandle` or `RuntimeAndHandle`
//!   still require a satisfying `ExecutionContext` at dispatch time; the plan
//!   lists their capability as available because the implementation is compiled
//!   and wired.

/// Returns the capability ids whose native implementations are registered.
pub fn Fn() -> Reactor::Capability::CapabilitySet {

	let mut Available = Reactor::Capability::CapabilitySet::new();

	for Descriptor in super::super::Descriptor::All::Fn() {
		Available.insert(Descriptor.capability);
	}

	Available
}
