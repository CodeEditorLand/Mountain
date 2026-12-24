//! # LibraryMountain::Test::RouteSmoke::Support::Rest_File: shared test helper

/// Finds a file under Rest's compiled tree (`Rest/Target/Microsoft/VSCode`).
pub fn Fn(Relative:&str) -> Option<std::path::PathBuf> {
	let mut Roots:Vec<std::path::PathBuf> = Vec::new();

	if let Ok(Cwd) = std::env::current_dir() {
		Roots.push(Cwd.join("../Rest/Target/Microsoft/VSCode"));

		Roots.push(Cwd.join("Element/Rest/Target/Microsoft/VSCode"));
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
		Url::{self, Initial_URL, Initial_URL_With},
	},
};
use crate::Support::ChildGuard::Struct::Struct as Child_Guard;
use crate::Support::Cocoon_Bootstrap_Paths::Fn as Cocoon_Bootstrap_Paths;
