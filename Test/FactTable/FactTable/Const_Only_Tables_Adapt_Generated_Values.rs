//! # LibraryMountain::Test::FactTable::FactTable::Const_Only_Tables_Adapt_Generated_Values: Const_Only_Tables_Adapt_Generated_Values

#[test]
fn Fn() {
	assert_eq!(Constants::RestConstants::NAME, "Constants");

	assert_eq!(
		Constants::RestConstants::rows().len(),
		Generated_Const_Count("Constants.rs")
	);

	assert_eq!(
		Find::Fn::<Constants::RestConstants>(
			"ManagedSettingsFileName",
			|Row| { Row.Name }
		)
		.expect("managed settings file name")
		.Value,
		LibraryMountain::Tables::Constants::ManagedSettingsFileName
	);

	assert_eq!(TauriConfig::TauriConfiguration::NAME, "TauriConfig");

	assert_eq!(
		TauriConfig::TauriConfiguration::rows().len(),
		Generated_Const_Count("TauriConfig.rs")
	);

	assert_eq!(
		Find::Fn::<TauriConfig::TauriConfiguration>("ProductName", |Row| {
			Row.Name
		})
		.expect("product name")
		.Value,
		LibraryMountain::Tables::TauriConfig::ProductName
	);

	assert_eq!(Lifecycle::RestLifecycle::NAME, "Lifecycle");

	assert_eq!(
		Lifecycle::RestLifecycle::rows().len(),
		Generated_Const_Count("Lifecycle.rs")
	);

	let Ready = Find::Fn::<Lifecycle::RestLifecycle>("Ready", |Row| Row.Name)
		.expect("ready phase");

	assert_eq!(Ready.Phase, LibraryMountain::Tables::Lifecycle::Ready);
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
				EffectClaims,
				Lifecycle,
				TauriConfig,
			},
		},
	},
};

use crate::Support::{
	Generated_Const_Count::Fn as Generated_Const_Count,
	Row_Count::Fn as Row_Count,
};
