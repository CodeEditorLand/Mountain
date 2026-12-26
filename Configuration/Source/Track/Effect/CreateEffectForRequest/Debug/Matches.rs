//! # CreateEffectForRequest::Debug::Matches: debugger method predicate
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for `debug.dap-response`, `Debug.Start`,
//!   `Debug.Stop`, `Debug.RegisterConfigurationProvider` and the MainThread
//!   debug-service methods (`startDebugging`, `stopDebugging`,
//!   `customDebugAdapterRequest`, `registerDebugConfigurationProvider`,
//!   `registerDebugAdapterDescriptorFactory`, `getDebugProtocolBreakpoint`,
//!   `registerBreakpoints`, `unregisterBreakpoints`, the `acceptDA*` events and
//!   the debug-visualizer/console registrations).
//!
//! ## Limits
//!
//! - Reads the generated `EffectClaims` table only; no effect construction.

/// Returns `true` when `MethodName` is one of the four debug methods.
pub fn Fn(MethodName:&str) -> bool {

	crate::EffectClaims::Claims("Debug").contains(&MethodName)
}
