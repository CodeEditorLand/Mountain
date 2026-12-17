//! # Build/Registry: command, route and terminal registry emitters
//!
//! ## What this is
//!
//! The generated registry tables Mountain's build script writes into
//! `Configuration/Source/Generated` from the rows stored in `Knowledge.redb`:
//! commands, routes and terminals.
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

	let Dir = Generated();

	::Build::Emit::Emit_Command_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitRouteRegistration(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_Route_Registration(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitTerminals(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_Terminals(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitServiceRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_Service_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitBoundaryRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_Boundary_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitChannelRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_Channel_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitProxyRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_Proxy_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitExtensionPointRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_ExtensionPoint_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitStateFamilyRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_StateFamily_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

pub(super) fn EmitMenuRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Build::Emit::Emit_Menu_Registry(Directives, Knowledge, Some(&Dir))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}
