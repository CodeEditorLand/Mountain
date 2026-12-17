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
//! - A missing store: an absent `Knowledge.redb` emits an empty registry
//!   rather than failing the build.

use super::*;

pub(super) fn EmitCommandRegistry(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Command::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Command_Registry(&Rows)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("Commands.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

pub(super) fn EmitRouteRegistration(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let mut Rows = Vec::new();

	let mut Capabilities = Vec::new();

	let mut Rails = Vec::new();

	if Knowledge.is_file() {
		Rows = Store::Route::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		Capabilities = Store::Capability::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		// The rails are the one reduced source for the active selection.
		let Existing = M!(Store::Rail::Read(Knowledge) |> Default);

		let Active = Store::Selection::Active(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		let Compositions = Store::Composition::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

		Rails = Store::Rail::Reduce(
			&Capabilities,
			&Compositions,
			&Rows,
			&Active.Composition,
			&Existing,
		)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
		.0;
	}

	let Text =
		Store::Emit::Route_Registration_For(&Rails, &Rows, &Capabilities)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("Routes.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}

pub(super) fn EmitTerminals(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	let Rows = if Knowledge.is_file() {
		Store::Terminal::Read(Knowledge)
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
	} else {
		Vec::new()
	};

	let Text = Store::Emit::Terminal_Registry(&Rows)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Store::Emit::Out("Terminals.rs", &Text)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}
