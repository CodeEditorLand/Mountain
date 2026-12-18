//! # Build/Cfg: cfg-flag emitter
//!
//! ## What this is
//!
//! Resolves the active rails from `Knowledge.redb`, derives the cfg flags
//! through the store query, and folds the parsed check-cfg/cfg directives
//! into the build record.
//!
//! ## What it refuses
//!
//! - A missing store: an absent `Knowledge.redb` emits no cfg flags rather than
//!   failing the build.
//! - A malformed directive: parsing fails before any directive is recorded.

use super::*;

pub(super) fn EmitCfgFlags(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	::Constructive::Emit::Emit_Cfg_Flags(Directives, Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}
