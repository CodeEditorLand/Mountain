//! # LibraryMountain::Test::FactTable: generic Rest-fact table tests
//!
//! ## Contract
//!
//! - `FactTable_Rows_Borrow_Their_Generated_Stores`: asserts the
//!   `AgentDirectories`, `EffectClaims`, `Freezes`, `Commands`, `Environment`
//!   and `Terminals` implementations expose the rows of their generated stores.
//! - `Const_Only_Tables_Adapt_Generated_Values`: asserts the const-only
//!   `Constants`, `TauriConfig` and `Lifecycle` adapters cover every generated
//!   constant and borrow its value.
//! - `Walk_And_Find_Are_Generic`: asserts `Rows`, `Walk`, `Find`, `Contains`
//!   and `Count` work through the `FactTable` bound.
//!
//! ## Limits
//!
//! - Static/type-level only: no runtime environment or build script.
//! - The const-only adapters list names; the drift test compares their row
//!   counts with the generated files' `pub const` lines but does not inspect
//!   the generated files' symbol names.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::Path;

use LibraryMountain::{
	FactTable,
	FactTable::{
		AgentDirectories,
		Commands,
		Constants,
		Contains,
		Count,
		EffectClaims,
		Environment,
		FactTable as FactTable_Trait,
		Find,
		Freezes,
		Lifecycle,
		TauriConfig,
		Terminals,
		Walk,
	},
};

/// Counts `pub const` declarations in a generated Rest file.
fn Generated_Const_Count(File:&str) -> usize {
	let Text = std::fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("Configuration")
			.join("Generated")
			.join("Rest")
			.join(File),
	)
	.expect("generated Rest file");

	Text.lines().filter(|Line| Line.starts_with("pub const ")).count()
}

/// Proves the trait bound is usable generically.
fn Row_Count<Table:FactTable_Trait>() -> usize { Table::rows().len() }

#[test]
fn FactTable_Rows_Borrow_Their_Generated_Stores() {
	assert_eq!(AgentDirectories::NAME, "AgentDirectories");

	assert_eq!(
		AgentDirectories::rows().len(),
		LibraryMountain::Tables::AgentDirectories::Rows.len()
	);

	assert_eq!(
		AgentDirectories::rows()[0].Path,
		LibraryMountain::Tables::AgentDirectories::Rows[0].Path
	);

	assert_eq!(EffectClaims::NAME, "EffectClaims");

	assert_eq!(
		EffectClaims::rows().len(),
		LibraryMountain::Tables::EffectClaims::Rows.len()
	);

	assert_eq!(
		EffectClaims::rows()[0].0,
		LibraryMountain::Tables::EffectClaims::Rows[0].0
	);

	assert_eq!(Freezes::NAME, LibraryMountain::Surface::Freezes::TABLE);

	assert_eq!(
		Freezes::rows().len(),
		LibraryMountain::Surface::Freezes::ALL.len()
	);

	assert_eq!(Freezes::rows(), LibraryMountain::Surface::Freezes::ALL);

	assert_eq!(Commands::NAME, "Commands");

	assert_eq!(
		Commands::rows().len(),
		LibraryMountain::Command::Registry::ALL.len()
	);

	assert_eq!(
		Commands::rows()[0].0,
		LibraryMountain::Command::Registry::ALL[0].0
	);

	assert_eq!(Environment::NAME, "Environment");

	assert_eq!(
		Environment::rows().len(),
		LibraryMountain::LandFixTier::ALL.len()
	);

	assert_eq!(Terminals::NAME, "Terminals");

	assert_eq!(
		Terminals::rows().len(),
		LibraryMountain::Binary::Shutdown::Exit::TERMINALS.len()
	);
}

#[test]
fn Const_Only_Tables_Adapt_Generated_Values() {
	assert_eq!(Constants::NAME, "Constants");

	assert_eq!(Constants::rows().len(), Generated_Const_Count("Constants.rs"));

	let Managed = Find::<Constants>("ManagedSettingsFileName", |Row| Row.Name)
		.expect("managed settings file name");

	assert_eq!(
		Managed.Value,
		LibraryMountain::Tables::Constants::ManagedSettingsFileName
	);

	assert_eq!(TauriConfig::NAME, "TauriConfig");

	assert_eq!(
		TauriConfig::rows().len(),
		Generated_Const_Count("TauriConfig.rs")
	);

	let Product = Find::<TauriConfig>("ProductName", |Row| Row.Name)
		.expect("product name");

	assert_eq!(
		Product.Value,
		LibraryMountain::Tables::TauriConfig::ProductName
	);

	assert_eq!(Lifecycle::NAME, "Lifecycle");

	assert_eq!(Lifecycle::rows().len(), Generated_Const_Count("Lifecycle.rs"));

	let Ready =
		Find::<Lifecycle>("Ready", |Row| Row.Name).expect("ready phase");

	assert_eq!(Ready.Phase, LibraryMountain::Tables::Lifecycle::Ready);
}

#[test]
fn Walk_And_Find_Are_Generic() {
	let mut Seen = 0usize;

	Walk::<AgentDirectories>(|_| Seen += 1);

	assert_eq!(Seen, AgentDirectories::rows().len());

	assert_eq!(Row_Count::<AgentDirectories>(), AgentDirectories::rows().len());

	let Agent = Find::<AgentDirectories>(".github/agents", |Row| Row.Path)
		.expect("agent directory");

	assert_eq!(Agent.Path, ".github/agents");

	assert!(Find::<AgentDirectories>("missing", |Row| Row.Path).is_none());

	let Claim =
		Find::<EffectClaims>("Commands", |Row| Row.0).expect("effect claim");

	assert_eq!(Claim.1, "executeCommand");

	assert_eq!(Claim.2, "Exact");

	let Command = Find::<Commands>("GitHub.copilot-chat", |Row| Row.0)
		.expect("command row");

	assert_eq!(Command.0, "GitHub.copilot-chat");

	assert_eq!(Count::<AgentDirectories>(), AgentDirectories::rows().len());

	assert!(Contains::<AgentDirectories>(".github/agents", |Row| Row.Path));

	assert!(!Contains::<AgentDirectories>("missing", |Row| Row.Path));

	assert_eq!(
		FactTable::Rows::<AgentDirectories>().len(),
		AgentDirectories::rows().len()
	);

	let mut Tables_Seen = 0usize;

	LibraryMountain::Tables::Walk::<AgentDirectories>(|_| Tables_Seen += 1);

	assert_eq!(Tables_Seen, AgentDirectories::rows().len());

	let Tables_Agent = LibraryMountain::Tables::Find::<AgentDirectories>(
		".github/agents",
		|Row| Row.Path,
	)
	.expect("tables find");

	assert_eq!(Tables_Agent.Path, ".github/agents");
}
