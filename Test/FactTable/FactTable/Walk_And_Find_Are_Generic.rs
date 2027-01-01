//! # LibraryMountain::Test::FactTable::FactTable::Walk_And_Find_Are_Generic: Walk_And_Find_Are_Generic

#[test]
fn Fn() {
	let mut Seen = 0usize;

	Walk::Fn::<AgentDirectories::RestAgentDirectories>(|_| Seen += 1);

	assert_eq!(Seen, AgentDirectories::RestAgentDirectories::rows().len());

	assert_eq!(
		Row_Count::<AgentDirectories::RestAgentDirectories>(),
		AgentDirectories::RestAgentDirectories::rows().len()
	);

	assert_eq!(
		Find::Fn::<AgentDirectories::RestAgentDirectories>(
			".github/agents",
			|Row| Row.Path
		)
		.expect("agent directory")
		.Path,
		".github/agents"
	);

	assert!(
		Find::Fn::<AgentDirectories::RestAgentDirectories>("missing", |Row| {
			Row.Path
		})
		.is_none()
	);

	assert_eq!(
		Find::Fn::<Commands::GeneratedCommands>("GitHub.copilot-chat", |Row| {
			Row.0
		})
		.expect("command row")
		.0,
		"GitHub.copilot-chat"
	);

	assert_eq!(
		Count::Fn::<AgentDirectories::RestAgentDirectories>(),
		AgentDirectories::RestAgentDirectories::rows().len()
	);

	assert!(Contains::Fn::<AgentDirectories::RestAgentDirectories>(
		".github/agents",
		|Row| Row.Path
	));

	assert!(!Contains::Fn::<AgentDirectories::RestAgentDirectories>(
		"missing",
		|Row| { Row.Path }
	));

	assert_eq!(
		FactTable::Contract::Rows::Fn::<AgentDirectories::RestAgentDirectories>().len(),

		AgentDirectories::RestAgentDirectories::rows().len()
	);

	let mut Tables_Seen = 0usize;

	LibraryMountain::Tables::Walk::Fn::<AgentDirectories::RestAgentDirectories>(
		|_| Tables_Seen += 1,
	);

	assert_eq!(
		Tables_Seen,
		AgentDirectories::RestAgentDirectories::rows().len()
	);

	assert_eq!(
		LibraryMountain::Tables::Find::Fn::<
			AgentDirectories::RestAgentDirectories,
		>(".github/agents", |Row| Row.Path,)
		.expect("tables find")
		.Path,
		".github/agents"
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
			Rest::{AgentDirectories, Constants, Lifecycle, TauriConfig},
		},
	},
};

use crate::Support::{
	Generated_Const_Count::Fn as Generated_Const_Count,
	Row_Count::Fn as Row_Count,
};
