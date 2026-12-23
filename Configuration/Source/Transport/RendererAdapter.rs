//! # LibraryMountain::Transport::RendererAdapter: transport-neutral renderer seam
//!
//! ## Contract
//!
//! - `RendererTransport`: the seam between Mountain's handlers/emitters and the
//!   renderer link. `Application_Handle` returns the Tauri `AppHandle` that
//!   owns the managed runtime; `Emit(Channel, Payload)` is the one event sink.
//! - `TauriRendererTransport`: wraps an `AppHandle`; `Emit` forwards through
//!   `AppHandle::emit` (current behavior) and `Application_Handle` returns the
//!   wrapped handle.
//! - `GrpcRendererTransport` (`RouteCocoon`): transport for
//!   `Vine.RendererService`; it carries the host `AppHandle` so dispatch is
//!   shared, `Attach(GrpcEmitter)` installs the emitter while a renderer stream
//!   is open, `Detach()` clears it, and `Emit` refuses until a stream is
//!   attached. The `VineGRPC`/`VineGRPCWeb` routes select the renderer gRPC
//!   client that opens the stream.
//! - `dispatch_renderer_method(Transport, Method, Params, CorrelationID) ->
//!   Result<Value, String>`: the one renderer dispatch path. Array params pass
//!   through, other values wrap in a one-element array, and the call is
//!   executed by `DispatchMatch::mountain_ipc_invoke` on the transport's
//!   handle.
//! - `emit(Channel, Payload)`: the transport-only emit port; it routes through
//!   the installed transport and refuses when none is installed.
//! - `Emit_On(Handle, Channel, Payload)`: the single emit entry every Mountain
//!   emitter site calls. It routes through the installed transport when one is
//!   present (gRPC while a renderer stream is attached) and otherwise emits
//!   through `Handle` exactly as before (Tauri behavior).
//! - `Bind(Handle)`: lazily installs a `TauriRendererTransport` from a Wry
//!   `AppHandle` when the port is unset; an explicit `Install` is never
//!   replaced.
//! - `MUST NOT` duplicate dispatch: `MountainIPCInvoke`,
//!   `ChannelServer::Registry` and `RendererService::Call` all call
//!   `dispatch_renderer_method`.
//!
//! ## Limits
//!
//! - One process-global transport at a time; multi-transport fan-out (Tauri and
//!   gRPC at once) is not implemented.
//! - Handlers still resolve the managed runtime through the Tauri `AppHandle`;
//!   the seam removes the handle from dispatch/channel call signatures, not
//!   from the handler layer.
//! - `GrpcRendererTransport::Emit` refuses until `RendererService` attaches its
//!   stream; before that the Tauri emit path is unchanged.
//! - A `TauriRendererTransport` installed with `Bind` broadcasts through that
//!   handle's `AppHandle::emit`, which is app-wide, so every window still
//!   receives the event.
//! - `Emit_On` emits directly through the supplied Tauri handle while no
//!   transport is installed; that is the pre-seam behavior and keeps the
//!   generic `AppHandle<R>` call sites (`WorkSpaceDelta`, `LifecyclePhase`)
//!   working unchanged.

use std::sync::{Arc, OnceLock};

use parking_lot::RwLock;
use serde_json::Value;
use tauri::{AppHandle, Emitter};

/// The renderer link: one dispatch handle and one event sink.
pub trait RendererTransport: Send + Sync {
	/// Tauri handle owning the managed `ApplicationRunTime`; `None` when the
	/// transport has no Tauri host.
	fn Application_Handle(&self) -> Option<AppHandle>;

	/// Emits one renderer event on `Channel`.
	///
	/// # Errors
	///
	/// Returns the transport error text when the event cannot be delivered.
	fn Emit(&self, Channel:&str, Payload:Value) -> Result<(), String>;
}

/// Current transport: forwards through a Tauri `AppHandle`.
pub struct TauriRendererTransport {
	/// Handle used for dispatch and every emitted event.
	Handle:AppHandle,
}

impl TauriRendererTransport {
	/// Wraps the given `AppHandle`.
	pub fn New(Handle:AppHandle) -> Self { Self { Handle } }
}

impl RendererTransport for TauriRendererTransport {
	fn Application_Handle(&self) -> Option<AppHandle> {
		Some(self.Handle.clone())
	}

	fn Emit(&self, Channel:&str, Payload:Value) -> Result<(), String> {
		self.Handle.emit(Channel, Payload).map_err(|Error| Error.to_string())
	}
}

/// Event sink attached by `RendererService` while a renderer stream is open.
#[cfg(feature = "RouteCocoon")]
pub type GrpcEmitter =
	Arc<dyn Fn(&str, Value) -> Result<(), String> + Send + Sync>;

/// Future transport: renderer traffic over `Vine.RendererService`.
#[cfg(feature = "RouteCocoon")]
pub struct GrpcRendererTransport {
	/// Host handle used for the shared dispatch path.
	Handle:AppHandle,

	/// Attached renderer emitter; `None` until a renderer stream attaches, so
	/// `Emit` refuses instead of silently dropping events.
	Attached:Arc<RwLock<Option<GrpcEmitter>>>,
}

#[cfg(feature = "RouteCocoon")]
impl GrpcRendererTransport {
	/// Wraps the host `AppHandle`.
	pub fn New(Handle:AppHandle) -> Self {
		Self { Handle, Attached:Arc::new(RwLock::new(None)) }
	}

	/// Attaches the emitter that fans events to the open renderer streams.
	pub fn Attach(&self, Emitter:GrpcEmitter) {
		*self.Attached.write() = Some(Emitter);
	}

	/// Detaches the emitter; `Emit` refuses again until a stream attaches.
	pub fn Detach(&self) { *self.Attached.write() = None; }

	/// Whether a renderer stream is currently attached.
	pub fn Is_Attached(&self) -> bool { self.Attached.read().is_some() }
}

#[cfg(feature = "RouteCocoon")]
impl RendererTransport for GrpcRendererTransport {
	fn Application_Handle(&self) -> Option<AppHandle> {
		Some(self.Handle.clone())
	}

	fn Emit(&self, Channel:&str, Payload:Value) -> Result<(), String> {
		let Attached = self.Attached.read().clone();

		let Some(Emitter) = Attached else {
			return Err(format!(
				"GrpcRendererTransport: renderer stream is not attached; cannot emit '{}'",
				Channel
			));
		};

		Emitter(Channel, Payload)
	}
}

/// Process-wide active renderer transport.
static Port:OnceLock<RwLock<Option<Arc<dyn RendererTransport>>>> =
	OnceLock::new();

/// The process-wide port slot.
fn Port_Slot() -> &'static RwLock<Option<Arc<dyn RendererTransport>>> {
	Port.get_or_init(|| RwLock::new(None))
}

/// Installs `Transport` as the active renderer transport.
pub fn Install(Transport:Arc<dyn RendererTransport>) {
	*Port_Slot().write() = Some(Transport);
}

/// Binds `Handle` as the Tauri transport when no transport is installed yet.
/// An explicitly installed transport is never replaced.
pub fn Bind(Handle:&AppHandle) {
	let mut Slot = Port_Slot().write();

	if Slot.is_none() {
		*Slot = Some(Arc::new(TauriRendererTransport::New(Handle.clone())));
	}
}

/// The active renderer transport, when one is installed.
pub fn Active() -> Option<Arc<dyn RendererTransport>> {
	Port_Slot().read().clone()
}

/// Central emitter port: sends `Payload` on `Channel` through the active
/// transport.
///
/// # Errors
///
/// Returns an error when no transport is installed or the transport refuses
/// the event.
pub fn emit(Channel:&str, Payload:Value) -> Result<(), String> {
	let Some(Transport) = Active() else {
		return Err("Renderer transport not installed".to_string());
	};

	Transport.Emit(Channel, Payload)
}

/// Single emit entry for every Mountain emitter site: routes through the
/// installed transport when one is present, otherwise emits through `Handle`
/// exactly as the pre-seam Tauri path did.
///
/// # Errors
///
/// Returns the transport error text (installed transport or Tauri emit).
pub fn Emit_On<R:tauri::Runtime>(
	Handle:&AppHandle<R>,

	Channel:&str,

	Payload:Value,
) -> Result<(), String> {
	match Active() {
		Some(Transport) => Transport.Emit(Channel, Payload),

		None => {
			Handle.emit(Channel, Payload).map_err(|Error| Error.to_string())
		},
	}
}

/// Central renderer dispatch path shared by `MountainIPCInvoke`, the channel
/// server and the future `RendererService::Call`.
///
/// # Errors
///
/// Returns an error when `Params` is not a valid array, when the transport has
/// no application handle, or when the delegated handler fails.
pub async fn dispatch_renderer_method(
	Transport:&dyn RendererTransport,

	Method:String,

	Params:Value,

	CorrelationID:Option<String>,
) -> Result<Value, String> {
	let Arguments:Vec<Value> = if Params.is_array() {
		M!(serde_json::from_value(Params) |> Context("Invalid params array"))?
	} else {
		vec![Params]
	};

	let Handle = Transport.Application_Handle().ok_or_else(|| {
		"Renderer transport has no application handle".to_string()
	})?;

	crate::IPC::WindServiceHandlers::DispatchMatch::mountain_ipc_invoke(
		Handle,
		Method,
		Arguments,
		CorrelationID,
	)
	.await
}
