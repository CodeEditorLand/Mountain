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
//! - Includes the Rest-derived `ContributionRegistry.rs`: typed contribution
//!   rows (`CONTRIBUTION_COMMANDS`, menus, keybindings, when-clauses,
//!   configurations, views, activations) from the Rest contribution facts and
//!   the route metadata in `Knowledge.redb`.
//! - `MUST NOT` edit these included files by hand: `Build.rs` regenerates the
//!   command/route tables and `Rest Fact` regenerates the contribution
//!   registry from `Knowledge.redb` and the contribution fact.
//!
//! ## Limits
//!
//! - The tables are only as current as the last `Build.rs` run against
//!   `Knowledge.redb`; an absent store emits empty tables.
//! - Does not check whether other Mountain source files use literal command
//!   ids.
//! - Includes three generated tables in one module; the generated files own
//!   the definitions.
//!
//! Schema index: includes the generated command catalogue and route table;
//! this file declares no item of its own.
#![allow(non_upper_case_globals)]
include!("../../Generated/Rest/Commands.rs");

include!("../../Generated/Rest/Routes.rs");

include!("../../../../Rest/Configuration/Generated/ContributionRegistry.rs");
