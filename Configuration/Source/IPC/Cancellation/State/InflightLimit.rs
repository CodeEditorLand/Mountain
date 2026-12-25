//! # LibraryMountain::IPC::Cancellation::State::InflightLimit: table ceiling
//!
//! ## Contract
//!
//! - `Const`: hard ceiling on the in-flight table, mirroring the tombstone cap
//!   in `TauriIPCServer/ReceiveMessage.rs`. Every entry is removed by
//!   `Consume::Fn` or `Settle::Fn`; the cap only exists so a lost settle (a
//!   panic between dispatch and return) cannot grow the table without bound. On
//!   overflow the table is cleared with a warning - in-flight requests lose
//!   their cancel binding but the IPC server keeps serving.
//!
//! ## Limits
//!
//! - Entries, not bytes; private to `Cancellation`.

/// Hard ceiling on the in-flight table, mirroring the tombstone cap in
/// `TauriIPCServer/ReceiveMessage.rs`. Every entry is removed by
/// [`super::Consume::Fn`] or [`super::Settle::Fn`]; the cap only exists so a
/// lost settle (a panic between dispatch and return) cannot grow the table
/// without bound. On overflow the table is cleared with a warning - in-flight
/// requests lose their cancel binding but the IPC server keeps serving.
pub(in crate::IPC::Cancellation) const Const:usize = 4096;
