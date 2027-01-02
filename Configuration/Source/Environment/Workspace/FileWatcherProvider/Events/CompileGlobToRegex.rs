//! # LibraryMountain::Environment::Workspace::FileWatcherProvider::Events::CompileGlobToRegex: translate a VS Code glob pattern into a `regex::Regex` so the native watcher can apply the caller's filter before paying for an IPC hop

/// Translate a VS Code glob pattern into a `regex::Regex` so the native
/// watcher can apply the caller's filter before paying for an IPC hop. A
/// small subset of the glob grammar is supported (`**`, `*`, `?`, `[...]`,
/// `{...,...}` alternation) - exactly what TypeScript-language-features and
/// the other ship-time extensions rely on. Compilation goes through the shared
/// bounded `Hosted::Regex::Compile::Fn`.
pub(crate) fn Fn(Pattern: &str) -> Option<regex::Regex> {
	let mut Regex = Hosted::Text::Builder::TextBuilderRow::New();

	// Case-insensitive on macOS + Windows where the OS is typically
	// case-insensitive; on case-sensitive Linux filesystems extensions commonly
	// still use lowercase patterns, so the flag is safe across all three
	// targets.
	if Spatial::Path::Ignore_Case::Const {
		Regex.Text("(?i)");
	}

	Regex.Char('^');

	let mut Chars = Pattern.chars().peekable();

	let mut InClass = false;

	while let Some(C) = Chars.next() {
		if InClass {
			if C == ']' {
				InClass = false;
			}

			Regex.Char(C);

			continue;
		}

		match C {
			'*' => {
				if Chars.peek() == Some(&'*') {
					Chars.next();

					if Chars.peek() == Some(&'/') {
						Chars.next();

						Regex.Text("(?:.*/)?");
					} else {
						Regex.Text(".*");
					}
				} else {
					Regex.Text("[^/]*");
				}
			},

			'?' => {
				Regex.Text("[^/]");
			},

			'[' => {
				Regex.Char('[');

				InClass = true;
			},

			'{' => {
				Regex.Text("(?:");
			},

			'}' => {
				Regex.Char(')');
			},

			',' => {
				Regex.Char('|');
			},

			'.' | '+' | '(' | ')' | '^' | '$' | '|' | '\\' => {
				Regex.Char('\\');

				Regex.Char(C);
			},

			_ => {
				Regex.Char(C);
			},
		}
	}

	Regex.Char('$');

	let Regex = Regex.Finish();

	Hosted::Regex::Compile::Fn(&Regex).ok()
}

use std::{
	path::PathBuf,
	sync::{Arc, Mutex},
	time::{Duration, Instant},
};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	FileSystem::Watcher::ContractWatcher as _,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
};
use async_trait::async_trait;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde_json::json;
use tokio::sync::mpsc as TokioMPSC;

use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;
