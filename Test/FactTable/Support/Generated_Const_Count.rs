//! # LibraryMountain::Test::FactTable::Support::Generated_Const_Count: shared test helper

/// Counts `pub const` declarations in a generated Rest file.
pub fn Fn(File: &str) -> usize {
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

use crate::Support::Row_Count::Fn as Row_Count;
