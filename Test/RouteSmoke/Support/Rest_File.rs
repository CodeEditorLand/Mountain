//! # LibraryMountain::Test::RouteSmoke::Support::Rest_File: shared test helper

/// Finds a file under Rest's compiled tree (`Rest/Target/Microsoft/VSCode`).
pub fn Fn(Relative: &str) -> Option<std::path::PathBuf> {
	let mut Roots: Vec<std::path::PathBuf> = Vec::new();

	if let Ok(CWD) = std::env::current_dir() {
		Roots.push(CWD.join("../Rest/Target/Microsoft/VSCode"));

		Roots.push(CWD.join("Element/Rest/Target/Microsoft/VSCode"));
	}

	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Roots.push(
				Dir.join("../../../../Element/Rest/Target/Microsoft/VSCode"),
			);
		}
	}

	Roots.into_iter().map(|Root| Root.join(Relative)).find(|Path| Path.exists())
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
	Cocoon_Bootstrap_Paths::Fn as Cocoon_Bootstrap_Paths,
};
