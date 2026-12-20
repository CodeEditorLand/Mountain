//! # Mountain::RPC::EchoAction::EchoActionServer: submission gate
//!
//! ## Contract
//!
//! - `Struct`: clonable submission gate holding an
//!   `Arc<ExtensionHostRegistry::Struct>`.
//! - `new() -> Self` and `Default`: create a gate with an empty registry.
//! - `Registry(&self) -> Arc<ExtensionHostRegistry::Struct>`: returns a clone
//!   of the shared registry handle.
//! - `Dispatch<F, T>(&self, Scheduler, Method, Task) -> Result<T, String>`:
//!   resolves the lane for `Method` through `ResolveMethodPriority::Fn`,
//!   submits `Task` to the Echo scheduler, and awaits its output through a
//!   oneshot channel.
//! - `MUST` tag each submission with the lane resolved from `Method`
//!   (mechanism: `Scheduler.Submit(..., Priority)`).
//! - Refuses a dropped reply channel with `Err("EchoAction task cancelled
//!   before completion")` (mechanism: oneshot receiver `map_err`).
//!
//! ## Limits
//!
//! - Does not cancel the submitted task or impose a timeout: `Dispatch` waits
//!   until the reply channel closes.
//! - Does not distinguish a task panic from a dropped sender: both surface as
//!   the cancellation error.
//! - Does not read `Registry`: `Dispatch` never consults it.
//! - `_Priority` is unused and only keeps the `EchoPriority` import referenced.
use std::sync::Arc;

use Echo::{
	Scheduler::Struct as Scheduler,
	Task::Priority::Enum as EchoPriority,
};
use tokio::sync::oneshot;

use crate::RPC::EchoAction::{ExtensionHostRegistry, ResolveMethodPriority};

/// Echo action server: submission gate that schedules extension host requests
/// on an Echo work-stealing scheduler.
#[derive(Clone)]
pub struct Struct {
	/// Shared extension-to-host registry.
	Registry:Arc<ExtensionHostRegistry::Struct>,
}

impl Default for Struct {
	/// Returns a gate with an empty registry.
	fn default() -> Self { Self::new() }
}

impl Struct {
	/// Creates a gate with an empty extension-host registry.
	pub fn new() -> Self {
		Self { Registry:Arc::new(ExtensionHostRegistry::Struct::new()) }
	}

	/// Returns a clone of the shared registry so tonic handlers can pass it
	/// into per-extension logic without threading it through the scheduler.
	pub fn Registry(&self) -> Arc<ExtensionHostRegistry::Struct> {
		self.Registry.clone()
	}

	/// Dispatches `Task` to the Echo scheduler on the lane chosen for `Method`,
	/// waits for completion, and returns the result.
	///
	/// # Errors
	///
	/// Returns `Err("EchoAction task cancelled before completion")` when the
	/// task's reply channel is dropped before it sends a value.
	pub async fn Dispatch<F, T>(
		&self,

		Scheduler:&Scheduler,

		Method:&str,

		Task:F,
	) -> Result<T, String>
	where
		F: std::future::Future<Output = T> + Send + 'static,
		T: Send + 'static, {
		let Priority = ResolveMethodPriority::Fn(Method);

		let (Sender, Receiver) = oneshot::channel::<T>();

		Scheduler.Submit(
			async move {
				let Output = Task.await;

				let _ = Sender.send(Output);
			},
			Priority,
		);

		Receiver.await.map_err(|_| {
			"EchoAction task cancelled before completion".to_string()
		})
	}
}

// Keeps the `EchoPriority` import referenced; the function is otherwise unused.
fn _Priority(P:EchoPriority) -> EchoPriority { P }
