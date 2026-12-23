//! # LibraryMountain::Command::Registry: generated command catalogue and routes
//!
//! ## Contract
//!
//! - Includes `Generated/Rest/Commands.rs`: `DIGEST`, `COUNT`, `ALL`,
//!   `Known(ID)` and the `ID::*` constants derived from `Store::Command` in
//!   `Knowledge.redb`.
//! - Includes `Generated/Rest/Routes.rs`: `ROUTE_DIGEST`, `ROUTES_BASE`,
//!   `ROUTES_CommandRelay` and `Routes()` derived from `Store::Route` in
//!   `Knowledge.redb`.
//! - `MUST NOT` edit either included file by hand: `Build.rs` regenerates them
//!   from `Knowledge.redb`.
//!
//! ## Limits
//!
//! - The tables are only as current as the last `Build.rs` run against
//!   `Knowledge.redb`; an absent store emits empty tables.
//! - Does not check whether other Mountain source files use literal command
//!   ids.
//! - Includes two generated tables in one module; the generated files own the
//!   definitions.
//!
//! Schema index: includes the generated command catalogue and route table;
//! this file declares no item of its own.
#![allow(non_upper_case_globals)]
include!("../../Generated/Rest/Commands.rs");

include!("../../Generated/Rest/Routes.rs");
