//! # Build/Cfg: cfg-flag emitter
//!
//! ## Contract
//!
//! - `EmitCfgFlags(<Directives>) -> Result<(), Box<dyn std::error::Error>>`:
//!   resolves the active rails from `Knowledge.redb`, derives the cfg flags,
//!   and folds the parsed check-cfg/cfg directives into `Directives`.
//! - `MUST` watch `Knowledge.redb` as a rebuild input (mechanism:
//!   `Constructive::Emit::Emit_Cfg_Flags`).
//!
//! ## Limits
//!
//! - An absent `Knowledge.redb` emits no cfg flags rather than failing the
//!   build.
//!
//! Because: parsing fails before any directive is recorded, so a malformed
//! directive never reaches the build record.

use super::*;

/// Emits cfg flags from the store into `Directives`.
///
/// # Errors
///
/// Returns an error when the store cannot be read or a cfg directive cannot
/// be parsed.
pub(super) fn EmitCfgFlags(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Constructive::Emit::Emit_Cfg_Flags(Directives, Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}
