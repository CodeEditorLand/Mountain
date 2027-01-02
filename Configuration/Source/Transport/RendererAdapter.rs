//! # LibraryMountain::Transport::RendererAdapter: transport-neutral renderer seam
//!
//! ## Contract
//!
//! - `Contract::RendererTransport::ContractRendererTransport`: the seam between
//!   Mountain's handlers/emitters and the renderer link. `Application_Handle`
//!   returns the Tauri `AppHandle` that owns the managed runtime;
//!   `Emit(Channel, Payload)` is the one event sink.
//! - `Transport::TauriRendererTransport::TransportTauriRendererTransport`:
//!   wraps an `AppHandle`; `Emit` forwards through `AppHandle::emit` (current
//!   behavior) and `Application_Handle` returns the wrapped handle.
//! - `Transport::gRPCRendererTransport::TransportgRPCRendererTransport`
//!   (`RouteCocoon`): transport for `Vine.RendererService`; it carries the host
//!   `AppHandle` so dispatch is shared,
//!   `Attach(Contract::gRPCEmitter::ContractgRPCEmitter)` installs the emitter
//!   while a renderer stream is open, `Detach()` clears it, and `Emit` refuses
//!   until a stream is attached. The `VinegRPC`/`VinegRPCWeb` routes select the
//!   renderer gRPC client that opens the stream.
//! - `Operations::DispatchRendererMethod::Fn(Transport, Method, Params,
//!   CorrelationID) -> Result<Value, String>`: the one renderer dispatch path.
//!   Array params pass through, other values wrap in a one-element array, and
//!   the call is executed by `DispatchMatch::Invoke::MountainIPCInvoke::Fn::Fn`
//!   on the transport's handle.
//! - `Operations::Emit::Fn(Channel, Payload)`: the transport-only emit port; it
//!   routes through the installed transport and refuses when none is installed.
//! - `Operations::EmitOn::Fn(Handle, Channel, Payload)`: the single emit entry
//!   every Mountain emitter site calls. It routes through the installed
//!   transport when one is present (gRPC while a renderer stream is attached)
//!   and otherwise offers coalescable renderer channels to
//!   `IPC::SkyEmit::Coalesce` and emits the rest through `Handle` (Tauri
//!   behavior). `sky://statusbar/*` channels target the `main` window on both
//!   the buffered flush and the inline fallback. `Payload` is generic over
//!   `Serialize`: the Tauri path serialises it directly without an intermediate
//!   `Value` tree, and a `Value` payload is forwarded without a deep clone
//!   (`IntoPayload` specializes at compile time).
//! - `Operations::Bind::Fn(Handle)`: lazily installs a
//!   `Transport::TauriRendererTransport::TransportTauriRendererTransport` from
//!   a Wry `AppHandle` when the port is unset; an explicit
//!   `Operations::Install::Fn` is never replaced.
//! - `MUST NOT` duplicate dispatch: `MountainIPCInvoke`,
//!   `ChannelServer::Registry` and `RendererService::Call` all call
//!   `Operations::DispatchRendererMethod::Fn`.
//!
//! ## Limits
//!
//! - One process-global transport at a time; multi-transport fan-out (Tauri and
//!   gRPC at once) is not implemented.
//! - Handlers still resolve the managed runtime through the Tauri `AppHandle`;
//!   the seam removes the handle from dispatch/channel call signatures, not
//!   from the handler layer.
//! - `Transport::gRPCRendererTransport::TransportgRPCRendererTransport::Emit`
//!   refuses until `RendererService` attaches its stream; before that the Tauri
//!   emit path is unchanged.
//! - A `Transport::TauriRendererTransport::TransportTauriRendererTransport`
//!   installed with `Operations::Bind::Fn` broadcasts through that handle's
//!   `AppHandle::emit`, which is app-wide, so every window still receives the
//!   event.
//! - `Operations::EmitOn::Fn` emits directly through the supplied Tauri handle
//!   while no transport is installed; that is the pre-seam behavior and keeps
//!   the generic `AppHandle<R>` call sites (`WorkSpaceDelta`, `LifecyclePhase`)
//!   working unchanged.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Contract;

pub mod Operations;

pub mod Transport;
