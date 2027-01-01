//! # LibraryMountain::IPC::CommandDescriptor::Context: runtime handles a row needs
//!
//! ## Contract
//!
//! - `Enum::Detached` rows run without any runtime handle.
//! - `Enum::Runtime` rows call an existing handler that needs the shared
//!   `Arc<ApplicationRunTime>`.
//! - `Enum::ApplicationHandle` rows call an existing handler or inline arm that
//!   needs only a Tauri `AppHandle` (output, notification, progress and
//!   `window:setTitle`); no runtime is required.
//! - `Enum::RuntimeAndHandle` rows call an existing router function whose
//!   signature also needs a Tauri `AppHandle`.
//!
//! ## Limits
//!
//! - Describes only the handles the row's native implementation needs; it does
//!   not describe whether the handle is available at call time.
//!   `ExecutionContext::Struct::Satisfies` checks that, and
//!   `Dispatch::TryWithContext` returns `None` when the carried context does
//!   not satisfy the row so the caller keeps the legacy dispatcher.

/// The runtime handles a descriptor's native implementation requires.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommandDescriptorContext {
	/// Runs without a runtime or application handle.
	Detached,

	/// Needs the shared application runtime.
	Runtime,

	/// Needs only a Tauri application handle, not the shared runtime.
	ApplicationHandle,

	/// Needs both the shared application runtime and a Tauri application
	/// handle.
	RuntimeAndHandle,
}
