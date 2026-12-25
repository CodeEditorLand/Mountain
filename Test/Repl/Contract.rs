//! # LibraryMountain::Test::ReplSmoke::Contract: static REPL contract gates
//!
//! Each child owns one test. These read Mountain source text and run with or
//! without a live REPL, so they are the always-on part of `ReplSmoke`.

#[path = "Contract/Repl_Stays_Opt_In.rs"]
pub mod Repl_Stays_Opt_In;

#[path = "Contract/Repl_Binds_Loopback_Literal.rs"]
pub mod Repl_Binds_Loopback_Literal;
