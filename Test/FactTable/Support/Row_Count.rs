//! # LibraryMountain::Test::FactTable::Support::Row_Count: shared test helper

/// Proves the trait bound is usable generically.
pub fn Fn<Table: FactTable_Trait>() -> usize { Table::rows().len() }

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
