//! # LibraryMountain::Test::ChannelCoverage: Wind command table vs Mountain handlers
//!
//! ## Contract
//!
//! - `Every_Wind_Command_On_A_Served_Prefix_Has_A_Handler`: every
//!   `"prefix:method"` string literal in
//!   `Element/Wind/Source/IPC/Channel.Table.ts` whose prefix is a registered
//!   `Registry::Channels::Const` prefix is handled method-exactly by Mountain's
//!   handler sources (`DispatchMatch.rs` plus every `.rs` under
//!   `IPC/WindServiceHandlers/`): the exact `"prefix:method"` literal appears,
//!   or the method is matched as a tuple `("prefix", "method")`, or the bare
//!   `"method"` literal appears (module `trim_start_matches` dispatch), or a
//!   referenced `Store::Foundation::Vocabulary::IPC` leaf `Const` equals the
//!   command. The event-only channel `profileStorageListener` (`onDidChange`)
//!   is allowed because its `DispatchMatch` arm returns an explicit typed
//!   `Method not found (event-only channel)`.
//! - `MUST` check at least 280 Wind commands (guards against a vacuous pass).
//!
//! ## Limits
//!
//! - Text scan of `Channel.Table.ts`, `DispatchMatch.rs`, handler modules and
//!   the `Vocabulary/` module tree; comments count as references.
//! - Only commands whose prefix is registered in `Registry::Channels::Const`
//!   are checked; unserved-prefix commands are ignored here (the
//!   `Workbench_Requested_Channels_Are_Registered` gate covers channel
//!   registration).

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "ChannelCoverage/Channel.rs"]
pub mod Channel;

#[path = "ChannelCoverage/Support.rs"]
mod Support;
