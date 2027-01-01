//! # LibraryMountain::ProcessManagement::CocoonManagement::State::CocoonPID: mirrored Cocoon PID
//!
//! ## Contract
//!
//! - `Const`: last-known PID of the Cocoon child process, mirrored so callers
//!   can read it without locking the supervisor state (e.g. from IPC handlers
//!   such as `extensionHostStarter:start`). Set after spawn and cleared by the
//!   supervisor event sink when the child exits. `0` means "not running".
//!
//! ## Limits
//!
//! - Atomic read only; it does not prove the process is alive.

/// Last-known PID of the Cocoon child process. Mirrored here so callers can
/// read it without locking the supervisor state (e.g. from IPC
/// handlers such as `extensionHostStarter:start`). Set after spawn and cleared
/// by the supervisor event sink when the child exits. `0` means "not running".
pub(crate) static Const: std::sync::atomic::AtomicU32 =
	std::sync::atomic::AtomicU32::new(0);
