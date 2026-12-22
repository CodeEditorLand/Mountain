//! # Protocol::Capability: what a registration actually represents upstream
//!
//! ## Contract
//!
//! - `Fn(<Editor>, <Provider>) -> Result<Vec<Struct>, Vec<String>>`: reads
//!   `SURFACE` under `<Editor>` and returns one row per registration with its
//!   wire name, kind, upstream method and `path:line` evidence.
//! - `Parameter(<Editor>, <Method>) -> Result<Vec<String>, Vec<String>>`: reads
//!   the parameter names one surface method declares.
//! - `MUST` report `API` and `Evidence` only when one exact candidate or one
//!   candidate match is found; ambiguity leaves both `None`.
//! - Refuses an unreadable surface or a method not on it with `Err` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not resolve an ambiguous provider kind by naming convention; it
//!   leaves the answer unresolved.
//! - Does not verify that the upstream method is actually called by the
//!   provider or that its types match.
//! - `Parameter` reads a single line up to the first `)` and does not parse a
//!   multi-line signature.
//!
//! Because: a wire name locates Mountain's handler, not the upstream
//! capability; the capability has to be read from the pinned Editor source.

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
	pub API:Option<String>,

	/// `path:line`, when a candidate was found.
	pub Evidence:Option<String>,
}

/// Derives the upstream identity of every registration.
///
/// # Errors
///
/// Returns a message naming the surface path when it cannot be read.
pub fn Fn(
	Editor:&Path,

	Provider:&[Provider::Struct],
) -> Result<Vec<Struct>, Vec<String>> {

	let Path = Editor.join(SURFACE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let Surface = Surface(&Text);

	let mut Out:Vec<Struct> = Vec::new();

	for Each in Provider {
		// VS Code spells some provider types with a `Document` prefix
		// (`DocumentColorProvider` for the `Color` kind) and some in the
		// singular (`ReferenceProvider` for `References`), so all three
		// spellings are candidates for the same kind.
		let Stem =
			Each.Provider.strip_suffix('s').unwrap_or(Each.Provider.as_str());

		let Documented = format!("Document{}", Each.Provider);

		let Candidates:Vec<&(String, String, usize)> = Surface
			.iter()
			.filter(|(_, Type, _)| {
				Type.starts_with(Each.Provider.as_str())

					|| Type.starts_with(Stem)

					|| Type.starts_with(Documented.as_str())
			})
			.collect();

		let Exact:Vec<&(String, String, usize)> = Candidates
			.iter()
			.filter(|(_, Type, _)| {
				let Name =
					Type.strip_suffix("Provider").unwrap_or(Type.as_str());

				Name == Each.Provider.as_str()

					|| Name == Stem
					|| Name == Documented.as_str()
			})
			.copied()
			.collect();

		let Selected = match (Exact.len(), Candidates.len()) {
			(1, _) => Some(Exact[0]),

			(0, 1) => Some(Candidates[0]),

			_ => None,
		};

		Out.push(Struct {
			API:Selected.map(|(Method, ..)| Method.clone()),

			Evidence:Selected.map(|(_, _, Line)| format!("{SURFACE}:{Line}")),

			Kind:Each.Provider.clone(),

			Wire:Each.Wire.clone(),
		});
	}

	Ok(Out)
}

/// The parameter names one surface method declares.
///
/// The wire forwards a selector, a provider, the extension and an `options`
/// bag. A method that declares more than the first two therefore depends on the
/// extras travelling inside `options`, which is the extension host's business
/// and not something this derivation can establish.
///
/// # Errors
///
/// Returns a message naming the surface path when it cannot be read, or when
/// `Method` is not found on the surface.
pub fn Parameter(
	Editor:&Path,

	Method:&str,
) -> Result<Vec<String>, Vec<String>> {

	let Path = Editor.join(SURFACE);

	let Text = M!(Take_Ok(std::fs::read_to_string(&Path), Each, Each, {
		return Err(vec![format!("{}: {Each}", Path.display())]);
	}));

	let Marker = format!("{Method}(");

	for Line in Text.lines() {
		let At = match Line.find(Marker.as_str()) {
			Some(Each) => Each + Marker.len(),

			None => continue,
		};

		let Rest = &Line[At..];

		let End = M!(Take_Some_Or(Rest.find(')'), Each, Rest.len()));

		let mut Names:Vec<String> = Vec::new();

		let mut Depth = 0;

		let mut Current = String::new();

		for Each in Rest[..End].chars() {
			match Each {
				'<' => {
					Depth += 1;

					Current.push(Each);
				},

				'>' => {
					Depth -= 1;

					Current.push(Each);
				},

				',' => {
					match Depth {
						0 => {
							Names.push(Current.clone());

							Current.clear();
						},

						_ => Current.push(Each),
					}
				},

				_ => Current.push(Each),
			}
		}

		Names.push(Current);

		return Ok(Names
			.into_iter()
			.map(|Each| {
				let Each = Each.trim();

				match Each.find(':') {
					Some(At) => Each[..At].trim().to_string(),

					None => Each.to_string(),
				}
			})
			.filter(|Each| !Each.is_empty())
			.collect());
	}

	Err(vec![format!("`{Method}` is not on the surface")])
}

/// The registration methods the surface declares: `(method, provider type,
/// line)`.
fn Surface(Text:&str) -> Vec<(String, String, usize)> {

	let mut Out:Vec<(String, String, usize)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Line = Line.trim();

		let Marker = "provider: vscode.";

		let At = M!(Take_Some_Or(Line.find(Marker), Each, continue));

		let Head = match Line.find('(') {
			Some(Each) => &Line[..Each],

			None => continue,
		};

		let Method = match Head.split_whitespace().last() {
			Some(Each) => Each.to_string(),

			None => continue,
		};

		let Rest = &Line[At + Marker.len()..];

		let End = M!(Take_Some_Or(
			Rest.find(|Each:char| Each == ',' || Each == ')'),

			Each,

			Rest.len()
		));

		Out.push((Method, Rest[..End].to_string(), Index + 1));
	}

	Out
}
