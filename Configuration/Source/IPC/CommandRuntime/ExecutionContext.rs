//! # LibraryMountain::IPC::CommandRuntime::ExecutionContext: typed runtime context for descriptor-backed commands
//!
//! ## Contract
//!
//! - `Struct` carries the optional `Arc<ApplicationRunTime>` and
//!   `AppHandle<Wry>` that descriptor-backed handlers may need.
//! - `Struct::Create(runtime, application_handle)` builds the production
//!   context; `Struct::Detached()` builds the context-free context used by
//!   `Dispatch::Try::Fn` and `Dispatch::TryWithPlan::Fn`.
//! - `RunTime()` and `ApplicationHandle()` expose the carried handles, or
//!   `None` in detached mode.
//! - `Satisfies(need)` reports whether the context carries the handles a
//!   descriptor row requires
//!   (`CommandDescriptor::Context::CommandDescriptorContext`): `Detached` is
//!   always satisfied, `Runtime` needs a runtime, `ApplicationHandle` needs an
//!   application handle (no runtime), and `RuntimeAndHandle` needs both a
//!   runtime and an application handle.
//!
//! ## Limits
//!
//! - Detached mode never synthesizes a Tauri handle or runtime. Rows that
//!   declare `Detached` (acknowledgements, `environment:get` and
//!   `workspaces:getRecentlyOpened`) still run and return `None` from
//!   `Dispatch::TryWithContext` for every row whose `context` need is not
//!   satisfied, so a detached caller keeps the legacy dispatcher.
//! - When a runtime is present, `environment:get` calls the existing
//!   `Configuration::EnvironmentGet::Fn` handler; when an application handle is
//!   present, the storage event wires emit `sky://storage/changed` before
//!   acknowledging.
//! - When a runtime is present, every runtime-dependent configuration, storage,
//!   workspace, search, `localPty` and `terminal` row calls its existing
//!   handler or router with the carried runtime (and handle where the router
//!   signature needs one).
//! - When an application handle is present, the output, notification, progress
//!   and `window:setTitle` rows call their existing handle-only handler or
//!   replicate the inline `window:setTitle` arm; none of them requires a
//!   runtime.

/// Optional runtime handles threaded into descriptor-backed dispatch.
#[derive(Clone)]
pub struct Struct {
	/// Shared application runtime, when one is available.
	RunTime: Option<Arc<ApplicationRunTime>>,

	/// Tauri application handle, when one is available.
	ApplicationHandle: Option<AppHandle<Wry>>,
}

impl Struct {
	/// Builds a context carrying the application runtime and Tauri handle.
	pub fn Create(
		RunTime: Arc<ApplicationRunTime>,

		ApplicationHandle: AppHandle<Wry>,
	) -> Self {
		Self {
			RunTime: Some(RunTime),

			ApplicationHandle: Some(ApplicationHandle),
		}
	}

	/// Builds the context-free context: no runtime and no Tauri handle.
	pub fn Detached() -> Self {
		Self { RunTime: None, ApplicationHandle: None }
	}

	/// The carried application runtime, or `None` in detached mode.
	pub fn RunTime(&self) -> Option<&Arc<ApplicationRunTime>> {
		self.RunTime.as_ref()
	}

	/// The carried Tauri application handle, or `None` in detached mode.
	pub fn ApplicationHandle(&self) -> Option<&AppHandle<Wry>> {
		self.ApplicationHandle.as_ref()
	}

	/// Whether this context carries the handles required by `Need`.
	pub fn Satisfies(
		&self,

		Need: crate::IPC::CommandDescriptor::Context::CommandDescriptorContext,
	) -> bool {
		match Need {
			crate::IPC::CommandDescriptor::Context::CommandDescriptorContext::Detached => true,

			crate::IPC::CommandDescriptor::Context::CommandDescriptorContext::Runtime => self.RunTime.is_some(),

			crate::IPC::CommandDescriptor::Context::CommandDescriptorContext::ApplicationHandle => {
				self.ApplicationHandle.is_some()
			},

			crate::IPC::CommandDescriptor::Context::CommandDescriptorContext::RuntimeAndHandle => {
				self.RunTime.is_some() && self.ApplicationHandle.is_some()
			},
		}
	}
}

use std::sync::Arc;

use tauri::{AppHandle, Wry};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
