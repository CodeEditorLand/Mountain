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
/// been sent (and either succeeded or timed out). Asks the shared supervisor
/// to stop the `"cocoon"` child when it is still active, cancels a pending
/// backoff and clears the mirrored PID. Safe to call with no stored child.
pub async fn Fn() { super::HardKillCocoonImpl::Fn().await }
