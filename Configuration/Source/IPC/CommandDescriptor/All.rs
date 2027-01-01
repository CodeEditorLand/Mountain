//! # LibraryMountain::IPC::CommandDescriptor::All: static command descriptor tables
//!
//! ## Contract
//!
//! - `File::Fn()` returns the expanded `file:*` descriptor table (feature
//!   `ReactorCommands`) in strict ascending wire order; `Domain::Fn()` returns
//!   the expanded non-file descriptor table (feature `ReactorDomainCommands`)
//!   in strict ascending wire order. `Find::Fn` binary-searches the compiled
//!   tables.
//! - Each slice is one `static` array expanded at compile time from its
//!   authored rows; the `const` assertions run `Expand::Valid` so a mis-sorted,
//!   duplicate, empty or drifting row is a compile error.
//!
//! ## Limits
//!
//! - Each slice exists only when its Cargo feature is compiled.

/// The file command descriptor table (`ReactorCommands`).
#[cfg(feature = "ReactorCommands")]
pub mod File {
	/// Feature gate compiled into every file descriptor row.
	pub const FEATURE_GATE: &str = "ReactorCommands";

	/// The file descriptor table expanded from `FileRows::ROWS` at compile
	/// time.
	static EXPANDED: [super::CommandDescriptor::Struct;
		super::Expand::FILE_ROW_COUNT] = super::Expand::File_All();

	/// The static file descriptor slice returned by `Fn()`.
	pub static DESCRIPTORS: &[super::CommandDescriptor::Struct] = &EXPANDED;

	/// The file descriptor table, sorted by wire.
	pub fn Fn() -> &'static [super::CommandDescriptor::Struct] { DESCRIPTORS }

	/// The authored row invariants are checked by const evaluation.
	const _: () = assert!(super::Expand::Valid(super::FileRows::ROWS, true));
}

/// The non-file command descriptor table (`ReactorDomainCommands`).
#[cfg(feature = "ReactorDomainCommands")]
pub mod Domain {
	/// Feature gate compiled into every domain descriptor row.
	pub const FEATURE_GATE: &str = "ReactorDomainCommands";

	/// The domain descriptor table expanded from `DomainRows::ROWS` at compile
	/// time.
	static EXPANDED: [super::CommandDescriptor::Struct;
		super::Expand::DOMAIN_ROW_COUNT] = super::Expand::Domain_All();

	/// The static domain descriptor slice returned by `Fn()`.
	pub static DESCRIPTORS: &[super::CommandDescriptor::Struct] = &EXPANDED;

	/// The domain descriptor table, sorted by wire.
	pub fn Fn() -> &'static [super::CommandDescriptor::Struct] { DESCRIPTORS }

	/// The authored row invariants are checked by const evaluation.
	const _: () = assert!(super::Expand::Valid(super::DomainRows::ROWS, false));
}
