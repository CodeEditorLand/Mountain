//! # Protocol::Stat: the four realisations of `FileSystem.Stat`
//!
//! ## Contract
//!
//! - `SOURCES`: the four files, by realisation name.
//! - `SUBJECT`: the function each realisation's policy is read from.
//! - `Fn(Root) -> Result<Vec<Realization::Struct>, Vec<String>>`: reads each
//!   file in `SOURCES`, collects the path segments named in its `SUBJECT`
//!   function (or the whole file when `SUBJECT` names none), and classifies its
//!   link policy, authority check and representation.
//! - `MUST` classify from observed segment names only; `CheckObserved` states
//!   that `PathSecurity` appears in the body, not that it dominates every path
//!   to the metadata call (mechanism: `match` on a `BBTreeSet`).
//! - Refuses an unreadable file, or a named subject function that is absent, by
//!   returning `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - A syntactic observation, not control-flow proof: presence of a call is the
//!   whole evidence.
//! - `Link` is `Unknown` when neither `metadata` nor `symlink_metadata` nor
//!   `StatFile` is named, and `Authority` is `Unknown` whenever `Link` is.
//!
//! Implementation detail: `Subject`, `Body`, `Method`, `Everything`, `Names`
//! and `Found` are private and used by `Fn` alone.

use std::path::Path;

use bbtree::unsync::BBTreeSet;

use super::Realization;

/// The four files, by realisation name.
pub const SOURCES:&[(&str, &str)] = &[
	(
		"NativeIPC",

		"Configuration/Source/IPC/WindServiceHandlers/FileSystem/Native/\
		 FileStatNative.rs",
	),

	(
		"ManagedIPC",

		"Configuration/Source/IPC/WindServiceHandlers/FileSystem/Managed/\
		 FileStat.rs",
	),

	("CocoonRPC", "Configuration/Source/RPC/CocoonService/FileSystem/Stat.rs"),

	(
		"CommonReader",

		"Configuration/Source/Environment/FileSystemProvider/ReadOperations.rs",
	),
];

/// The function each realisation's policy is read from.
pub const SUBJECT:&[(&str, &str)] = &[
	("NativeIPC", "Fn"),

	("ManagedIPC", "Fn"),

	("CocoonRPC", "Fn"),

	("CommonReader", "StatFileImpl"),
];

/// Derive the four realisations from one Mountain root.
pub fn Fn(Root:&Path) -> Result<Vec<Realization::Struct>, Vec<String>> {

	let mut Out:Vec<Realization::Struct> = Vec::new();

	for (Name, Relative) in SOURCES {
		let Parsed = crate::Track::Read::Fn(&Root.join(Relative))?;

		let Names = match Subject(SUBJECT, Name) {
			Some(Function) => Body(&Parsed, Function)?,

			None => Everything(&Parsed),
		};

		let Link = match (
			Names.contains("symlink_metadata"),

			Names.contains("metadata"),

			Names.contains("StatFile"),
		) {
			(true, true, _) => "FollowAndIdentifyLink",

			(true, false, _) => "InspectLink",

			(false, true, _) => "FollowTarget",

			(false, false, true) => "Delegated",

			_ => "Unknown",
		};

		// The presence of a check is evidence, not proof: it does not establish
		// that the check dominates every path to the metadata call. Reporting
		// `Checked` would turn a syntactic observation into a security claim.
		let Authority = match (Names.contains("PathSecurity"), Link) {
			(_, "Unknown") => "Unknown",

			(true, _) => "CheckObserved",

			(false, "Delegated") => "Delegated",

			(false, _) => "NoLocalCheckObserved",
		};

		let Representation = match *Name {
			"NativeIPC" => "IStat",

			"CocoonRPC" => "StatResponse",

			_ => "CommonDTO",
		};

		Out.push(Realization::Struct {
			Authority:Authority.to_string(),

			File:Relative.to_string(),

			Link:Link.to_string(),

			Name:Name.to_string(),

			Representation:Representation.to_string(),
		});
	}

	Ok(Out)
}

/// The function name that is the subject of one realisation.
fn Subject(
	Table:&'static [(&'static str, &'static str)],

	Name:&str,
) -> Option<&'static str> {

	for (Each, Function) in Table {
		match *Each == Name {
			true => return Some(*Function),

			false => {},
		}
	}

	None
}

/// Every path segment named in one function body.
fn Body(
	Source:&syn::File,

	Name:&str,
) -> Result<BBTreeSet<String>, Vec<String>> {

	match crate::Track::Function::Fn(Source, Name) {
		Some(Each) => Ok(Names(&Each.block)),

		None => Method(Source, Name),
	}
}

/// Every path segment named in one function or method body.
///
/// The subject may be a free function or an impl method, so both are searched;
/// a reader that only looked at items would report the file as having no
/// subject.
fn Method(
	Source:&syn::File,

	Name:&str,
) -> Result<BBTreeSet<String>, Vec<String>> {

	// The subject may be a free function (`StatFileImpl` in the Common
	// reader) or an impl method.
	for Each in &Source.items {
		let syn::Item::Fn(Function) = Each else {
			continue;
		};

		match Function.sig.ident == Name {
			true => return Ok(Names(&Function.block)),

			false => {},
		}
	}

	for Each in &Source.items {
		let syn::Item::Impl(Value) = Each else {
			continue;
		};

		for One in &Value.items {
			let syn::ImplItem::Fn(Function) = One else {
				continue;
			};

			match Function.sig.ident == Name {
				true => return Ok(Names(&Function.block)),

				false => {},
			}
		}
	}

	Err(vec![format!("no `{Name}` function or method")])
}

/// Every path segment named in one file.
fn Everything(Source:&syn::File) -> BBTreeSet<String> {

	let mut Visitor = Found { Found:BBTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Visitor, Source);

	Visitor.Found
}

/// Every path segment named in one block.
fn Names(Block:&syn::Block) -> BBTreeSet<String> {

	let mut Visitor = Found { Found:BBTreeSet::new() };

	syn::visit::Visit::visit_block(&mut Visitor, Block);

	Visitor.Found
}

/// The segment names a walk collects.
struct Found {

	Found:BBTreeSet<String>,
}

impl<'ast> syn::visit::Visit<'ast> for Found {

	fn visit_path(&mut self, Node:&'ast syn::Path) {
		for Segment in &Node.segments {
			self.Found.insert(Segment.ident.to_string());
		}

		syn::visit::visit_path(self, Node);
	}

	fn visit_expr_method_call(&mut self, Node:&'ast syn::ExprMethodCall) {
		self.Found.insert(Node.method.to_string());

		syn::visit::visit_expr_method_call(self, Node);
	}
}
