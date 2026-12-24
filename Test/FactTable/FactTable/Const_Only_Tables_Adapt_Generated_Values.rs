//! # LibraryMountain::Test::FactTable::FactTable::Const_Only_Tables_Adapt_Generated_Values: Const_Only_Tables_Adapt_Generated_Values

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

use crate::Support::Generated_Const_Count::Fn as Generated_Const_Count;
use crate::Support::Row_Count::Fn as Row_Count;

#[test]
fn Fn() {
	assert_eq!(Constants::Struct::NAME, "Constants");

	assert_eq!(Constants::Struct::rows().len(), Generated_Const_Count("Constants.rs"));

	let Managed = Find::Fn::<Constants::Struct>("ManagedSettingsFileName", |Row| Row.Name)
		.expect("managed settings file name");

	assert_eq!(
		Managed.Value,
		LibraryMountain::Tables::Constants::ManagedSettingsFileName
	);

	assert_eq!(TauriConfig::Struct::NAME, "TauriConfig");

	assert_eq!(
		TauriConfig::Struct::rows().len(),
		Generated_Const_Count("TauriConfig.rs")
	);

	let Product = Find::Fn::<TauriConfig::Struct>("ProductName", |Row| Row.Name)
		.expect("product name");

	assert_eq!(
		Product.Value,
		LibraryMountain::Tables::TauriConfig::ProductName
	);

	assert_eq!(Lifecycle::Struct::NAME, "Lifecycle");

	assert_eq!(Lifecycle::Struct::rows().len(), Generated_Const_Count("Lifecycle.rs"));

	let Ready =
		Find::Fn::<Lifecycle::Struct>("Ready", |Row| Row.Name).expect("ready phase");

	assert_eq!(Ready.Phase, LibraryMountain::Tables::Lifecycle::Ready);

}
