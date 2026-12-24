//! # LibraryMountain::Environment::Transport::IPCProvider::Requests::Dispatch: request sending and priority dispatch
//!
//! Router for the request-sending and priority-dispatch methods; each child
//! owns one method.

#[path = "SendRequestRaw.rs"]
pub mod SendRequestRaw;

#[path = "SendRequestCancellableRaw.rs"]
pub mod SendRequestCancellableRaw;

#[path = "SendRequestDeduplicated.rs"]
pub mod SendRequestDeduplicated;

#[path = "SendRequestWithPriority.rs"]
pub mod SendRequestWithPriority;

#[path = "AcquirePrioritySlot.rs"]
pub mod AcquirePrioritySlot;

#[path = "RunPriorityDispatcher.rs"]
pub mod RunPriorityDispatcher;
