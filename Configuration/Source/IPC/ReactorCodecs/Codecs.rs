//! # LibraryMountain::IPC::ReactorCodecs::Codecs: derived method codec collection
//!
//! ## Contract
//!
//! - `From_Schema` derives one `MethodCodec` per descriptor with a signature,
//!   in ascending id order, and never panics on any signature text.
//! - `Build` compiles from `ReactorSchema::Canonical::Current()` when the
//!   `ReactorSchema` feature is enabled and returns an empty collection
//!   otherwise.
//! - `Current` builds once per process behind `OnceLock` and returns the shared
//!   reference.
//! - `find(id)` binary-searches the id-sorted codecs and returns `None` when
//!   absent; `len`, `is_empty`, `iter`, `methods` and `summary` are
//!   deterministic.
//!
//! ## Limits
//!
//! - Codecs are immutable after construction and validate structure only.
//! - The collection includes descriptors from every canonical mechanism that
//!   carries a signature (vscode API rows and synthesized command descriptors),
//!   not only extension-host API calls.

/// Sorted, id-unique collection of schema-derived method codecs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Codecs {
	/// Method codecs sorted by id.
	methods: Vec<MethodCodec>,
}

impl Codecs {
	/// Derive codecs from every descriptor of `Schema` that has a signature.
	pub fn From_Schema(Schema: &Schema) -> Self {
		let mut Methods: Vec<MethodCodec> = Schema
			.iter()
			.filter_map(|Descriptor| {
				Descriptor.signature.as_ref().map(|Signature| {
					MethodCodec::From_Descriptor(Descriptor, Signature)
				})
			})
			.collect();

		Methods.sort_by(|Left, Right| Left.id.cmp(&Right.id));

		Methods.dedup_by(|Later, Earlier| Later.id == Earlier.id);

		Self { methods: Methods }
	}

	/// Build codecs from the process-wide canonical schema when the
	/// `ReactorSchema` feature is compiled in; otherwise return an empty set.
	pub fn Build() -> Self {
		#[cfg(feature = "ReactorSchema")]
		{
			Self::From_Schema(
				crate::IPC::ReactorSchema::Canonical::Canonical::Current(),
			)
		}

		#[cfg(not(feature = "ReactorSchema"))]
		{
			Self { methods: Vec::new() }
		}
	}

	/// The process-wide codec collection, built once on first access.
	pub fn Current() -> &'static Self {
		static CURRENT: OnceLock<Codecs> = OnceLock::new();

		CURRENT.get_or_init(Self::Build)
	}

	/// Number of method codecs.
	pub fn len(&self) -> usize { self.methods.len() }

	/// Whether the collection holds no codecs.
	pub fn is_empty(&self) -> bool { self.methods.is_empty() }

	/// Method codecs in ascending id order.
	pub fn iter(&self) -> std::slice::Iter<'_, MethodCodec> {
		self.methods.iter()
	}

	/// Method codecs in ascending id order.
	pub fn methods(&self) -> &[MethodCodec] { &self.methods }

	/// Look up one method codec by exact id.
	pub fn find(&self, ID: &str) -> Option<&MethodCodec> {
		self.methods
			.binary_search_by(|Method| Method.id.as_str().cmp(ID))
			.ok()
			.map(|Index| &self.methods[Index])
	}

	/// Deterministic summary counts over this collection.
	pub fn summary(&self) -> Summary { Summary::Build(self) }
}

use std::sync::OnceLock;

use Reactor::Schema::Schema::Schema;

use super::{MethodCodec, Summary};
