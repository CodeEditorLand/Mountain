//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::HardKillCocoon: force-terminate Cocoon
//!
//! ## Contract
//!
//! - `Fn()`: force-terminates the stored child after shutdown through
//!   `HardKillCocoonImpl::Fn`.
//!
//! ## Limits
//!
//! - Delegates to the implementation leaf; see `HardKillCocoonImpl` for the
//!   full kill and registry-clear contract.

/// Post-shutdown hard-kill: called after the `$shutdown` gRPC notification has
/// been sent (and either succeeded or timed out). Grabs the stored `Child`
/// handle and force-terminates it if still alive, then clears the handle and
/// sets `IsRunning = false`. Safe to call with no stored child (no-op).
pub async fn Fn() { super::HardKillCocoonImpl::Fn().await }
