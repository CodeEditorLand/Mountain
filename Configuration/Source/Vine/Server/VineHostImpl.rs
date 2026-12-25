//! # LibraryMountain::Vine::Server::VineHostImpl: renderer emitter and SCM markers
//!
//! ## Contract
//!
//! - `TauriRendererEmitter::Struct::New(<Handle>) -> Self`: wraps a Tauri
//!   `AppHandle`; `Emit(<Channel>, <Payload>)` forwards the event through the
//!   renderer transport port
//!   (`Transport::RendererAdapter::Operations::EmitOn::Fn`).
//! - `UpdateSCMGroupMarkers::Fn(<RunTime>, <SCMHandle>, <GroupID>,
//!   <ResourceStates>)`: reads resource objects from an array payload
//!   (`resourceUri`, else `sourceUri`, else `uri`), skips entries with no URI,
//!   and replaces the provider group's marker list.
//! - `MUST NOT` panic on a non-array payload: the `match` on `as_array` treats
//!   `None` as an empty list.
//!
//! ## Limits
//!
//! - `Emit` discards the transport emit result because the
//!   `RendererEmitter::Trait` trait returns `()`; a delivery failure is
//!   invisible to the caller.
//! - `UpdateSCMGroupMarkers::Fn` discards the registry update result and does
//!   not report malformed entries beyond skipping a missing URI.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod TauriRendererEmitter;

pub mod UpdateSCMGroupMarkers;
