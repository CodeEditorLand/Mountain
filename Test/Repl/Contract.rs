//! # LibraryMountain::Test::ReplSmoke::Contract: static REPL contract gate
//!
//! Each child owns one test. The gate reads the Cargo manifest and runs with or
//! without a live REPL, so it is the always-on part of `ReplSmoke`.

#[path = "Contract/Repl_Stays_Opt_In.rs"]
pub mod Repl_Stays_Opt_In;
