//! # Protocol::Stat: the four realisations of `FileSystem.Stat`
//!
//! ## What this is
//!
//! Reads each of the four files that answer a stat request and records the
//! calls each one makes: `symlink_metadata` (inspect the link), `metadata`
//! (follow it), `PathSecurity` (check authority), `StatFile` (delegate to the
//! provider).
//!
//! ## Why it exists
//!
//! The differences are behavioural, not stylistic. The native IPC path does not
//! follow a link and does not check authority; the Cocoon RPC path follows it
//! and does not check authority; the Common reader does both; the legacy
//! managed IPC delegates to the Common reader. A caller that swaps one for
//! another changes what the file system is asked and what the caller is allowed
//! to ask for. Recording the matrix makes the swap a visible decision.
//!
//! ## What it refuses
//!
//! - A text search: the calls are read from the parsed body, so a mention in a
//!   doc comment is not a call.
//! - A whole-file verdict where a function is the subject: the Common reader's
//!   policy is read from `StatFile` alone, because the same file implements
//!   reads with a different policy.
//! - An invented policy: a body whose calls are not classified is `Unknown`.

use std::{collections::BTreeSet, path::Path};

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
fn Body(Source:&syn::File, Name:&str) -> Result<BTreeSet<String>, Vec<String>> {
	match crate::Track::Function::Fn(Source, Name) {
		Some(Each) => Ok(Names(&Each.block)),

		None => Method(Source, Name),
	}
}

/// Every path segment named in one method body.
///
/// The Common reader's `StatFile` is an impl method, not a free function, and a
/// reader that only looks at items would report the file as having no subject.
fn Method(
	Source:&syn::File,

	Name:&str,
) -> Result<BTreeSet<String>, Vec<String>> {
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
fn Everything(Source:&syn::File) -> BTreeSet<String> {
	let mut Visitor = Found { Found:BTreeSet::new() };

	syn::visit::Visit::visit_file(&mut Visitor, Source);

	Visitor.Found
}

/// Every path segment named in one block.
fn Names(Block:&syn::Block) -> BTreeSet<String> {
	let mut Visitor = Found { Found:BTreeSet::new() };

	syn::visit::Visit::visit_block(&mut Visitor, Block);

	Visitor.Found
}

/// The segment names a walk collects.
struct Found {
	Found:BTreeSet<String>,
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
