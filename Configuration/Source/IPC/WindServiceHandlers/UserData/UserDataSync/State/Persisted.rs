//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::Persisted: state record
//!
//! ## Contract
//!
//! - `Load::Fn() -> State`: reads `{ account, machines, autoSync, lastSyncTime
//!   }` from `State::StatePath::Fn` through `State::OpenState::Fn`, with the
//!   active product store; a missing record yields the defaults.
//! - `Fn(Value: &State) -> Result<(), String>`: writes `{ account, machines,
//!   autoSync, lastSyncTime }` through `Hosted::Persistence::Store::Modify`.
//!
//! ## Limits
//!
//! - One record; concurrent processes rely on the owner's per-path gate only
//!   in-process.

pub mod Load;

pub mod Fn;
