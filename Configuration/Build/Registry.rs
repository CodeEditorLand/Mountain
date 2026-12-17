//! # Build/Registry: command, route and terminal registry emitters
//!
//! ## What this is
//!
//! The generated registry tables Mountain's build script writes into
//! `OUT_DIR` from the rows stored in `Knowledge.redb`: commands, routes and
//! terminals.
//!
//! ## What it refuses
//!
//! - A missing store: an absent `Knowledge.redb` emits an empty registry rather
//!   than failing the build.

use super::*;

pub(super) fn EmitCommandRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	::Build::Emit::Emit_Command_Registry(Directives, Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitRouteRegistration(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	::Build::Emit::Emit_Route_Registration(Directives, Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitTerminals(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	::Build::Emit::Emit_Terminals(Directives, Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}
