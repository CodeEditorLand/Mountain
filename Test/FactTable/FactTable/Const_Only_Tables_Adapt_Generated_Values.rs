//! # LibraryMountain::Test::FactTable::FactTable::Const_Only_Tables_Adapt_Generated_Values: Const_Only_Tables_Adapt_Generated_Values

#[test]
fn Fn() {
	assert_eq!(Constants::RestConstants::NAME, "Constants");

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
		Find::Fn::<TauriConfig::TauriConfiguration>("ProductName", |Row| {
			Row.Name
		})
		.expect("product name")
		.Value,
		LibraryMountain::Tables::TauriConfig::ProductName
	);

	assert_eq!(Lifecycle::RestLifecycle::NAME, "Lifecycle");

	let Ready = Find::Fn::<Lifecycle::RestLifecycle>("Ready", |Row| Row.Name)
		.expect("ready phase");

	assert_eq!(Ready.Phase, LibraryMountain::Tables::Lifecycle::Ready);
}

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

use crate::Support::Row_Count::Fn as Row_Count;
