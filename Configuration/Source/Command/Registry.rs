//! # LibraryMountain::Command::Registry: generated command catalogue and command gateway
//!
//! ## Contract
//!
//! - Includes `Generated/Rest/Commands.rs`: `DIGEST`, `COUNT`, `ALL`,
//!   `Known(ID)` and the `ID::*` constants derived from `Store::Command` in
//!   `Knowledge.redb`.
//! - Includes Mountain's generated `Generated/ContributionRegistry.rs` (written
//!   by `Rest Fact` into Mountain's generated tree): the folded runtime command
//!   gateway rows (`CONTRIBUTION_COMMANDS`: id, handler key, argument contract
//!   key, routed flag, capability and state) for routed, relay and
//!   argument-bearing commands. The full command, menu, keybinding,
//!   when-clause, configuration, view and activation rows live in
//!   `Target/Knowledge.redb` as `Derived::ContributionRegistry` rows. The
//!   gateway lookups (`Contribution_Command_Of`, `Contribution_Gateway_Routed`,
//!   `Contribution_Gateway_Relay_IDs`, `Contribution_Gateway_Arguments`,
//!   `Contribution_Gateway_Index`) are the single command registration and
//!   argument-contract surface; Mountain no longer includes the separate
//!   `Generated/Rest/Routes.rs` projection.
//! - `MUST NOT` edit these included files by hand: `Build.rs` regenerates the
//!   command table under `Generated/Rest/` and `Rest Fact` regenerates
//!   `Generated/ContributionRegistry.rs` from `Knowledge.redb` and the
//!   contribution fact.
//!
//! ## Limits
//!
//! - The tables are only as current as the last `Build.rs`/`Rest Fact` run
//!   against `Knowledge.redb`; an absent store emits empty tables.
//! - Does not check whether other Mountain source files use literal command
//!   ids.
//! - Includes two generated tables in one module; the generated files own the
//!   definitions.
//!
//! Schema index: includes the generated command catalogue and gateway;
//! this file declares no item of its own.
#![allow(non_upper_case_globals)]
include!("../../Generated/Rest/Commands.rs");

include!("../../Generated/ContributionRegistry.rs");

/// Container/Carrier projection of the generated command catalogue and contribution gateway rows.
pub mod Projection;
