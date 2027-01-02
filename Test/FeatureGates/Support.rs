//! # LibraryMountain::Test::FeatureGates::Support: shared test helpers
//!
//! - `CargoTable`: the generated typed Cargo/feature/test-target table (emitted
//!   by `Maintain::Derivation::CargoTable`, never hand-edited); the feature and
//!   reactor-table helpers read it instead of parsing `Cargo.toml`.

#[path = "Support/CargoTable.rs"]
pub mod CargoTable;

#[path = "Support/Cfg_Features.rs"]
pub mod Cfg_Features;

#[path = "Support/Features.rs"]
pub mod Features;

#[path = "Support/ROUTE_FEATURES.rs"]
pub mod ROUTE_FEATURES;

#[path = "Support/Read_Tree.rs"]
pub mod Read_Tree;

#[path = "Support/Reactor_Table.rs"]
pub mod Reactor_Table;

#[path = "Support/Rust_Files.rs"]
pub mod Rust_Files;

#[path = "Support/UNWIRED_ALLOWLIST.rs"]
pub mod UNWIRED_ALLOWLIST;
