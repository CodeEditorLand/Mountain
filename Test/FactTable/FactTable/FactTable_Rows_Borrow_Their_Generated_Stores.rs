//! # LibraryMountain::Test::FactTable::FactTable::FactTable_Rows_Borrow_Their_Generated_Stores: FactTable_Rows_Borrow_Their_Generated_Stores

#[test]
fn Fn() {

	assert_eq!(AgentDirectories::RestAgentDirectories::NAME, "AgentDirectories");

	assert_eq!(
		AgentDirectories::RestAgentDirectories::rows().len(),

		LibraryMountain::Tables::AgentDirectories::Rows.len()
	);

	assert_eq!(
		AgentDirectories::RestAgentDirectories::rows()[0].Path,

		LibraryMountain::Tables::AgentDirectories::Rows[0].Path
	);

	assert_eq!(Freezes::GeneratedFreezes::NAME, LibraryMountain::Surface::Freezes::TABLE);

	assert_eq!(
		Freezes::GeneratedFreezes::rows().len(),

		LibraryMountain::Surface::Freezes::ALL.len()
	);

	assert_eq!(Freezes::GeneratedFreezes::rows(), LibraryMountain::Surface::Freezes::ALL);

	assert_eq!(Commands::GeneratedCommands::NAME, "Commands");

	assert_eq!(
		Commands::GeneratedCommands::rows().len(),

		LibraryMountain::Command::Registry::ALL.len()
	);

	assert_eq!(
		Commands::GeneratedCommands::rows()[0].0,

		LibraryMountain::Command::Registry::ALL[0].0
	);

	assert_eq!(Environment::GeneratedEnvironment::NAME, "Environment");

	assert_eq!(
		Environment::GeneratedEnvironment::rows().len(),

		LibraryMountain::LandFixTier::ALL.len()
	);

	assert_eq!(Terminals::GeneratedTerminalsRow::NAME, "Terminals");

	assert_eq!(
		Terminals::GeneratedTerminalsRow::rows().len(),

		LibraryMountain::Binary::Shutdown::Exit::TERMINALS.len()
	);
}

use std::path::Path;

use LibraryMountain::{
	FactTable,
	FactTable::{
		Contract::{
			Contains,
			Count,
			Find,
			Rows,
			Trait::FactTableContract as FactTable_Trait,
			Walk,
		},
		Tables::{
			Generated::{Commands, Environment, Freezes, Terminals},
			Rest::{
				AgentDirectories,
				Constants,
				Lifecycle,
				TauriConfig,
			},
		},
	},
};

use crate::Support::Row_Count::Fn as Row_Count;
