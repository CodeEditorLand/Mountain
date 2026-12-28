//! # LibraryMountain::IPC::ReactorCommands::ExecutionContext: typed runtime context for file commands
//!
//! ## Contract
//!
//! - `Struct` carries the optional `Arc<ApplicationRunTime>` and
//!   `AppHandle<Wry>` that descriptor-backed file handlers may need.
//! - `Struct::Create(runtime, application_handle)` builds the production
//!   context; `Struct::Detached()` builds the context-free context used by
//!   `Dispatch::Try::Fn` and tests.
//! - `RunTime()` and `ApplicationHandle()` expose the carried handles, or
//!   `None` in detached mode.
//!
//! ## Limits
//!
//! - Detached mode never synthesizes a Tauri handle or runtime; commands that
//!   only need the runtime for best-effort Cocoon notifications and
//!   will-file-operation participants execute their filesystem work directly
//!   instead of calling the native handler.
//! - Runtime-only handlers whose core effect goes through `RunTime.Environment`
//!   (the managed `file:readBinary` / `file:writeBinary` providers) are not
//!   descriptor-backed in this slice.

/// Optional runtime handles threaded into descriptor-backed dispatch.
#[derive(Clone)]
pub struct Struct {

	/// Shared application runtime, when one is available.
	RunTime:Option<Arc<ApplicationRunTime>>,

	/// Tauri application handle, when one is available.
	ApplicationHandle:Option<AppHandle<Wry>>,
}

impl Struct {

	/// Builds a context carrying the application runtime and Tauri handle.
	pub fn Create(
		RunTime:Arc<ApplicationRunTime>,

		ApplicationHandle:AppHandle<Wry>,
	) -> Self {
		Self {
			RunTime:Some(RunTime),

			ApplicationHandle:Some(ApplicationHandle),
		}
	}

	/// Builds the context-free context: no runtime and no Tauri handle.
	pub fn Detached() -> Self { Self { RunTime:None, ApplicationHandle:None } }

	/// The carried application runtime, or `None` in detached mode.
	pub fn RunTime(&self) -> Option<&Arc<ApplicationRunTime>> {
		self.RunTime.as_ref()
	}

	/// The carried Tauri application handle, or `None` in detached mode.
	pub fn ApplicationHandle(&self) -> Option<&AppHandle<Wry>> {
		self.ApplicationHandle.as_ref()
	}
}

use std::sync::Arc;

use tauri::{AppHandle, Wry};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
