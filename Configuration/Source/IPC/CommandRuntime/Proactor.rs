//! # LibraryMountain::IPC::CommandRuntime::Proactor: completion-driven reply proactor
//!
//! ## Contract
//!
//! - `Struct` implements `Reactor::Actor::Proactor`; its completion is
//!   `Completion::Struct { wire, outcome, reply }` and its event is
//!   `Event::Enum::Completed { wire, ok }`.
//! - `ImplProactor::completed` MUST send `outcome` through `reply` and push the
//!   `Completed` event into the outbox.
//! - One process-wide proactor serves every descriptor-backed command slice.
//!
//! ## Limits
//!
//! - The proactor holds no state; ordering comes from the bounded FIFO
//!   completion mailbox and the batched runner.
//! - `Event::Enum` has no observers yet; the runner's sink is a no-op.

/// Unit proactor that fulfils caller replies from completed command work.
pub struct Struct;

pub mod Completion;

pub mod Event;

pub mod ImplProactor;
