//! # LibraryMountain::Test::Depth: behavior contracts for the depth features
//!
//! ## Contract
//!
//! - `Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty`: drives
//!   the public `MergedConfigurationStateDTO::SetValue`/`GetValue` contract:
//!   `a.b` stores the leaf under its parent object, a scalar intermediate is
//!   replaced by an object, and an empty path is refused.
//! - `Configuration_State_Keeps_Global_And_Memory_Layers`: drives the public
//!   `ConfigurationState::State`: `SetGlobalValue("a.b")` nests under `a`, the
//!   in-memory layer round-trips, and a too-deep path leaves the global tree
//!   unchanged.
//! - `Debug_And_Task_IPC_Routes_Delegate_To_Providers`: drives the generated
//!   debug ownership gate:
//!   `LibraryMountain::Generated_Transport_SurfaceDescriptor::Admit_Owner`
//!   admits the `MainThreadDebugServiceShape.$startDebugging` row for its
//!   `StockRenderer` descriptor owner and refuses a foreign `Mountain` owner,
//!   and `Owner_Gate("StockRenderer")` admits `StockRenderer` and refuses
//!   `Mountain` through `Common::Surface::Runtime::OwnerGate::Admit`.
//!
//! ## Limits
//!
//! - Behavior contracts only; these tests do not scan source text for wiring
//!   markers.
//! - No Tauri `AppHandle` or extension host is constructed.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

#[path = "Depth/Configuration.rs"]
pub mod Configuration;

#[path = "Depth/IPC.rs"]
pub mod IPC;