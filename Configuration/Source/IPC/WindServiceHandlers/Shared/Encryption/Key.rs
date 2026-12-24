//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Encryption::Key: machine-stable encryption key derivation
//!
//! ## Contract
//!
//! - `Dispatch::Fn::Fn() -> Result<[u8; 32], String>`: returns the process-wide
//!   256-bit key derived as `SHA-256("Land-Encryption-v1" + machine_id)` from
//!   the macOS `IOPlatformUUID`, Linux `/etc/machine-id` (then dbus) or Windows
//!   `MachineGuid`.
//! - `MUST` cache the result, including failure, for the process lifetime.
//! - Refuses a missing machine-bound seed with `"encryption unavailable:
//!   machine ID lookup failed"` (mechanism: `Result`, `Option`).
//!
//! ## Limits
//!
//! - Uses a fixed domain prefix; the key is stable for the machine and is not
//!   rotated.
//! - A failed lookup is cached and never retried.
//!
//! Implementation detail: `State::DerivedKey`, `Derive::ComputeKey` and
//! `Derive::ReadMachineID` are private and used only by `Dispatch::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod State;

pub mod Derive;

pub mod Dispatch;
