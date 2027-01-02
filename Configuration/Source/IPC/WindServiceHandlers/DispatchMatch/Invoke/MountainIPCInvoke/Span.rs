//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Span: fast-path span helpers
//!
//! ## Contract
//!
//! - Declares `IPCSpanName` (the shared `land:mountain:ipc:{command}` span name
//!   with an `:error` suffix on failure) and `EmitFastPathSpan` (the single
//!   OTLP span for an outcome returned by a Reactor fast path).
//!
//! ## Limits
//!
//! - Pure name formatting and cfg-gated span emission; dispatch and
//!   reachability live in `Fn::Fn` and `DomainFastPath`.

pub mod IPCSpanName;

pub mod EmitFastPathSpan;
