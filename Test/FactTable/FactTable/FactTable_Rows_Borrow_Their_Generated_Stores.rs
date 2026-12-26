//! # LibraryMountain::Test::FactTable::FactTable::FactTable_Rows_Borrow_Their_Generated_Stores: FactTable_Rows_Borrow_Their_Generated_Stores

#[test]
fn Fn() {

	assert_eq!(AgentDirectories::Struct::NAME, "AgentDirectories");

	assert_eq!(
		AgentDirectories::Struct::rows().len(),

		LibraryMountain::Tables::AgentDirectories::Rows.len()
	);

	assert_eq!(
		AgentDirectories::Struct::rows()[0].Path,

		LibraryMountain::Tables::AgentDirectories::Rows[0].Path
	);

	assert_eq!(EffectClaims::Struct::NAME, "EffectClaims");

	assert_eq!(
		EffectClaims::Struct::rows().len(),

		LibraryMountain::Tables::EffectClaims::Rows.len()
	);

	assert_eq!(
		EffectClaims::Struct::rows()[0].0,

		LibraryMountain::Tables::EffectClaims::Rows[0].0
	);

	assert_eq!(Freezes::Struct::NAME, LibraryMountain::Surface::Freezes::TABLE);

	assert_eq!(
		Freezes::Struct::rows().len(),

		LibraryMountain::Surface::Freezes::ALL.len()
	);

	assert_eq!(Freezes::Struct::rows(), LibraryMountain::Surface::Freezes::ALL);

	assert_eq!(Commands::Struct::NAME, "Commands");

	assert_eq!(
		Commands::Struct::rows().len(),

		LibraryMountain::Command::Registry::ALL.len()
	);

	assert_eq!(
		Commands::Struct::rows()[0].0,

		LibraryMountain::Command::Registry::ALL[0].0
	);

	assert_eq!(Environment::Struct::NAME, "Environment");

	assert_eq!(
		Environment::Struct::rows().len(),

		LibraryMountain::LandFixTier::ALL.len()
	);

	assert_eq!(Terminals::Struct::NAME, "Terminals");

	assert_eq!(
		Terminals::Struct::rows().len(),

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
			Trait::Trait as FactTable_Trait,
			Walk,
		},
		Tables::{
			Generated::{Commands, Environment, Freezes, Terminals},
			Rest::{
				AgentDirectories,
				Constants,
				EffectClaims,
				Lifecycle,
				TauriConfig,
			},
		},
	},
};

use crate::Support::Row_Count::Fn as Row_Count;
