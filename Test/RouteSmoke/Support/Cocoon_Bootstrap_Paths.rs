//! # LibraryMountain::Test::RouteSmoke::Support::Cocoon_Bootstrap_Paths: shared test helper

/// Finds the Cocoon sidecar bootstrap entry (`Main.js`).
pub fn Fn() -> Vec<std::path::PathBuf> {

	let mut Candidates = Vec::new();

	if let Ok(CWD) = std::env::current_dir() {
		Candidates.push(
			CWD.join(
				"../Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
			),
		);

		Candidates.push(CWD.join(
			"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
		));
	}

	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Candidates.push(Dir.join(
				"../../../../Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
			));
		}
	}

	Candidates
}

use std::{
	io::{BufRead, BufReader},
	process::{Child, Command, Stdio},
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use LibraryMountain::{
	ProcessManagement::ServerManagement,
	Route::{
		self,
		Dimension::{ExtensionHost, Shell, Transport, Workbench},
		Lookup::Preset,
		Resolution::{self, From_Pairs, Validate},
		URL::{self, Initial_URL, Initial_URL_With},
	},
};

use crate::Support::{
	ChildGuard::Struct::SupportChildGuard as Child_Guard,
	Rest_File::Fn as Rest_File,
};
