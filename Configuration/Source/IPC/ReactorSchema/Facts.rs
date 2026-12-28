//! # LibraryMountain::IPC::ReactorSchema::Facts: typed compile-time Rest fact projections
//!
//! ## Contract
//!
//! - `API_Rows` MUST be the typed compile-time projection of the Rest
//!   `Store::Upstream::VSCodeAPI` rows, emitted by `Rest Inspect Fact` into
//!   `Configuration/Generated/Fact/VSCodeAPI.rs`; nothing is copied by hand and
//!   no JSON document is embedded.
//! - `DTS_Surface`, `DTS_Namespaces`, `DTS_Declarations` and `DTS_Members` MUST
//!   be the typed compile-time projection of the Rest
//!   `Store::Upstream::{VSCodeDTS, VSCodeDTSSurface}` rows, emitted into
//!   `Configuration/Generated/Fact/VSCodeDts.rs`.
//!
//! ## Limits
//!
//! - The projections are read-only static data compiled into the binary;
//!   editing the generated files changes the next build only.
//! - Effect claims are not embedded: the drift test reads the typed
//!   `Store::Upstream::EffectClaim` rows from `Target/Knowledge.redb`.

pub use crate::{
	Generated_Fact_VSCodeAPI::{Row as APIRow, Rows as API_Rows},
	Generated_Fact_VSCodeDts::{
		Declarations as DTS_Declarations,
		Entry as DTSEntry,
		Members as DTS_Members,
		Namespaces as DTS_Namespaces,
		Surface as DTS_Surface,
	},
};
