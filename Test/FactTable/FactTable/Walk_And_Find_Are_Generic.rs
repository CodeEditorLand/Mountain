//! # LibraryMountain::Test::FactTable::FactTable::Walk_And_Find_Are_Generic: Walk_And_Find_Are_Generic

#[test]
fn Fn() {
	let mut Seen = 0usize;

	Walk::Fn::<AgentDirectories::Struct>(|_| Seen += 1);

	assert_eq!(Seen, AgentDirectories::Struct::rows().len());

	assert_eq!(Row_Count::<AgentDirectories::Struct>(), AgentDirectories::Struct::rows().len());

	let Agent = Find::Fn::<AgentDirectories::Struct>(".github/agents", |Row| Row.Path)
		.expect("agent directory");

	assert_eq!(Agent.Path, ".github/agents");

	assert!(Find::Fn::<AgentDirectories::Struct>("missing", |Row| Row.Path).is_none());

	let Claim =
		Find::Fn::<EffectClaims::Struct>("Commands", |Row| Row.0).expect("effect claim");

	assert_eq!(Claim.1, "executeCommand");

	assert_eq!(Claim.2, "Exact");

	let Command = Find::Fn::<Commands::Struct>("GitHub.copilot-chat", |Row| Row.0)
		.expect("command row");

	assert_eq!(Command.0, "GitHub.copilot-chat");

	assert_eq!(Count::Fn::<AgentDirectories::Struct>(), AgentDirectories::Struct::rows().len());

	assert!(Contains::Fn::<AgentDirectories::Struct>(".github/agents", |Row| Row.Path));

	assert!(!Contains::Fn::<AgentDirectories::Struct>("missing", |Row| Row.Path));

	assert_eq!(
		FactTable::Contract::Rows::Fn::<AgentDirectories::Struct>().len(),
		AgentDirectories::Struct::rows().len()
	);

	let mut Tables_Seen = 0usize;

	LibraryMountain::Tables::Walk::Fn::<AgentDirectories::Struct>(|_| Tables_Seen += 1);

	assert_eq!(Tables_Seen, AgentDirectories::Struct::rows().len());

	let Tables_Agent = LibraryMountain::Tables::Find::Fn::<AgentDirectories::Struct>(
		".github/agents",
		|Row| Row.Path,
	)
	.expect("tables find");

	assert_eq!(Tables_Agent.Path, ".github/agents");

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

use crate::Support::Generated_Const_Count::Fn as Generated_Const_Count;
use crate::Support::Row_Count::Fn as Row_Count;
