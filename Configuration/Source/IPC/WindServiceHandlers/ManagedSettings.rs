//! # Mountain::IPC::WindServiceHandlers::ManagedSettings: managed-settings channels
//!
//! ## What this is
//!
//! Handlers for the two desktop workbench channels that deliver enterprise
//! managed settings: `fileManagedSettings` (`getRawManagedSettings`,
//! `getManagedSettings`) reads the well-known `managed-settings.json` file and
//! normalizes it into the canonical dot-key bag, and `nativeManagedSettings`
//! (`getManagedSettings`, `updatePolicyDefinitions`) reads the OS-native
//! policy store (macOS `defaults`, Windows registry) for the policy
//! definitions the workbench registered. It declares `FileGetManaged`,
//! `FileGetRaw`, `NativeGetManaged`, `NativeUpdatePolicyDefinitions`,
//! `Normalize`, `Paths`, `Router` and `State`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   handler.

pub mod FileGetManaged;

pub mod FileGetRaw;

pub mod NativeGetManaged;

pub mod NativeUpdatePolicyDefinitions;

pub mod Normalize;

pub mod Paths;

pub mod Router;

pub mod State;
