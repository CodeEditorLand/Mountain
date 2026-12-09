//! # Protocol::Capability: what a registration actually represents upstream
//!
//! ## What this is
//!
//! For each language-provider registration Mountain implements, the upstream
//! extension-API method it stands for - derived from the pinned Editor
//! checkout's ext-host surface, with the line it was found on.
//!
//! ## Why it exists
//!
//! `register_hover_provider` is a wire name: it locates Mountain's handler. It
//! is not the capability. The capability is `vscode.languages.registerHoverProvider`,
//! declared and implemented in the Editor tree, and a wire name that no longer
//! corresponds to one is a binding nobody can qualify. Deriving the upstream
//! name and its locator turns a static string into a referential fact - and
//! makes the failure mode visible: an unmatched wire is reported, not assumed.
//!
//! ## What it refuses
//!
//! - A naming convention: `Completion` maps to `registerCompletionItemProvider`,
//!   not to `registerCompletionProvider`, so the method is read from the source
//!   rather than assembled from the kind.
//! - A guess on ambiguity: two candidate methods for one kind leave the answer
//!   unresolved.
//! - A silent miss: an unresolved wire is an empty answer for that wire, and the
//!   caller reports it as a demand.

use std::path::Path;

use crate::Track::Provider;

/// The ext-host surface, relative to the Editor root.
pub const SURFACE:&str = "src/vs/workbench/api/common/extHost.api.impl.ts";

/// One wire name, what it represents, and where that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The wire name Mountain implements.
	pub Wire:String,

	/// The provider kind.
	pub Kind:String,

	/// The upstream method, when exactly one candidate was found.
	pub Api:Option<String>,

	/// `path:line`, when a candidate was found.
	pub Evidence:Option<String>,
}

/// Derive the upstream identity of every registration.
pub fn Fn(Editor:&Path, Provider:&[Provider::Struct]) -> Result<Vec<Struct>, Vec<String>> {
	let Path = Editor.join(SURFACE);

	let Text = match std::fs::read_to_string(&Path) {
		Ok(Each) => Each,

		Err(Each) => {
			return Err(vec![format!("{}: {Each}", Path.display())]);
		},
	};

	let Surface = Surface(&Text);

	let mut Out:Vec<Struct> = Vec::new();

	for Each in Provider {
		let Candidates:Vec<&(String, String, usize)> = Surface
			.iter()
			.filter(|(_, Type, _)| Type.starts_with(Each.Provider.as_str()))
			.collect();

		let Exact:Vec<&(String, String, usize)> = Candidates
			.iter()
			.filter(|(_, Type, _)| *Type == format!("{}Provider", Each.Provider))
			.copied()
			.collect();

		let Selected = match (Exact.len(), Candidates.len()) {
			(1, _) => Some(Exact[0]),

			(0, 1) => Some(Candidates[0]),

			_ => None,
		};

		Out.push(Struct {
			Wire:Each.Wire.clone(),

			Kind:Each.Provider.clone(),

			Api:Selected.map(|(Method, _, _)| Method.clone()),

			Evidence:Selected.map(|(_, _, Line)| format!("{SURFACE}:{Line}")),
		});
	}

	Ok(Out)
}

/// The registration methods the surface declares: `(method, provider type, line)`.
fn Surface(Text:&str) -> Vec<(String, String, usize)> {
	let mut Out:Vec<(String, String, usize)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Line = Line.trim();

		let Marker = "provider: vscode.";

		let At = match Line.find(Marker) {
			Some(Each) => Each,

			None => continue,
		};

		let Head = match Line.find('(') {
			Some(Each) => &Line[..Each],

			None => continue,
		};

		let Method = match Head.split_whitespace().last() {
			Some(Each) => Each.to_string(),

			None => continue,
		};

		let Rest = &Line[At + Marker.len()..];

		let End = match Rest.find(|Each:char| Each == ',' || Each == ')') {
			Some(Each) => Each,

			None => Rest.len(),
		};

		Out.push((Method, Rest[..End].to_string(), Index + 1));
	}

	Out
}
