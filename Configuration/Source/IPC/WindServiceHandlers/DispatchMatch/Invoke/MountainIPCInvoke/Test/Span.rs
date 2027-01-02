//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::Span: fast-path span helper tests
//!
//! ## Contract
//!
//! - Declares the two `Span::IPCSpanName::Fn` tests: the shared
//!   `land:mountain:ipc:{command}` convention and the `:error` suffix on
//!   failure only.
//!
//! ## Limits
//!
//! - Pure span-name formatting tests; no span is emitted and no telemetry
//!   exporter is contacted.

pub mod Only_Failed_Outcomes_Carry_The_Error_Suffix;

pub mod Span_Name_Matches_The_IPC_Convention;
