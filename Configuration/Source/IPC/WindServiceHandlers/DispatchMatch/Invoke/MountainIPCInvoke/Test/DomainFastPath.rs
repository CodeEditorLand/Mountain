//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath: domain fast-path admission tests
//!
//! ## Contract
//!
//! - Declares one leaf per test over
//!   `DomainFastPath::{FamilyTierOf,FamilyStaysNative,Applies}`: storage,
//!   search, terminal/localPty, output/debug, tasks, git tier gates,
//!   provider-relay exclusions, ungated families, keybinding/decorations,
//!   notification/progress, decoration read exclusion, every descriptor row,
//!   ungated classification, forwarded SCM mutation and uncovered/unknown
//!   wires.
//! - Each leaf owns one `#[test] pub fn Fn()`; fixtures live in
//!   `Test::Support`.
//!
//! ## Limits
//!
//! - Pure classification tests over the vocabulary constants and descriptor
//!   rows; no IPC request is dispatched and no sidecar is contacted.

pub mod Every_Descriptor_Row_Is_Classified_And_Follows_Only_Its_Own_Tier_Gate;

pub mod Git_Wires_Follow_The_SCM_Tier_Gate;

pub mod Keybinding_And_Decorations_Families_Are_Ungated_Descriptor_Rows;

pub mod Notification_And_Progress_Families_Are_Ungated_Descriptor_Rows;

pub mod Output_And_Debug_Families_Follow_Their_Tier_Gates;

pub mod Provider_Backed_Decoration_Read_Is_Excluded_From_The_Fast_Path;

pub mod Provider_Relay_Wires_That_Await_Provider_Callbacks_Are_Excluded;

pub mod Search_Wires_Follow_The_Search_Tier_Gate;

pub mod Storage_Wires_Follow_The_Storage_Tier_Gate;

pub mod Tasks_Wires_Are_Never_Intercepted_By_The_Native_Fast_Path;

pub mod Terminal_And_Local_PTY_Wires_Follow_The_Terminal_Tier_Gate;

pub mod Unconditionally_Forwarded_SCM_Mutation_Is_Never_Admitted;

pub mod Uncovered_And_Unknown_Wires_Are_Not_Intercepted;

pub mod Ungated_Domain_Families_Stay_Native;

pub mod Ungated_Families_Are_Classified_Without_A_Tier_Gate;
