//! # LibraryMountain::Environment::Transport::IPCProvider::Requests: IPC request leaves
//!
//! ## Categories
//!
//! - `Dispatch` groups the request-sending and priority-dispatch methods:
//!   `SendRequestRaw`, `SendRequestCancellableRaw`,
//!   `SendRequestDeduplicated`, `SendRequestWithPriority`,
//!   `AcquirePrioritySlot` and `RunPriorityDispatcher`.
//! - `Diagnostics` groups the error-mapping and timing helpers:
//!   `MapVineError`, `WarnIfSlow` and `RecordRequestSpan`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Requests::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Dispatch;

pub mod Diagnostics;

pub use Dispatch::*;

pub use Diagnostics::*;
