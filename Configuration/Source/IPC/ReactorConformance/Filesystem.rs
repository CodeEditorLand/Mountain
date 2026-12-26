//! # LibraryMountain::IPC::ReactorConformance::Filesystem: differential filesystem conformance suite
//!
//! ## Contract
//!
//! - `Fn()` builds one behavioural `Suite` named `"FileSystem::Differential"`
//!   for family `"FileSystem"`.
//! - With `ReactorCommands` compiled, the suite iterates
//!   `ReactorCommands::Descriptor::All::Fn()` in table order (strict ascending
//!   wire order) and appends the differential cases registered for each wire. A
//!   descriptor wire with no registered cases appends a `Gap` check so it can
//!   never be certified `Exact`.
//! - Each case compares the native handler with
//!   `ReactorCommands::Dispatch::Try::Fn(wire, arguments)` and records `Passed`
//!   only on exact outcome parity; mismatches record `Failed` with both
//!   observed outcomes.
//! - Without `ReactorCommands` compiled, the suite holds one `Unsupported`
//!   check naming the missing feature.
//!
//! ## Limits
//!
//! - The native handlers are the oracle; this suite detects drift between the
//!   two paths but does not independently specify expected results.
//! - Fixtures live under a unique `Runtime::TempDir` removed when the suite
//!   finishes; cases never depend on the current working directory.

use Reactor::Conformance::{Check, Suite};

#[cfg(feature = "ReactorCommands")]
mod Compare;

#[cfg(feature = "ReactorCommands")]
mod Exists;

#[cfg(feature = "ReactorCommands")]
mod ReadFile;

#[cfg(feature = "ReactorCommands")]
mod Readdir;

#[cfg(feature = "ReactorCommands")]
mod Realpath;

#[cfg(feature = "ReactorCommands")]
mod Stat;

#[cfg(feature = "ReactorCommands")]
mod WriteFile;

/// Builds the differential filesystem conformance suite.
pub fn Fn() -> Suite {
	#[cfg(feature = "ReactorCommands")]
	{
		super::Runtime::Run(async {
			let Dir = super::Runtime::TempDir::Fn("filesystem");

			let mut Checks:Vec<Check> = Vec::new();

			for Descriptor in crate::IPC::ReactorCommands::Descriptor::All::Fn()
			{
				let Wire = Descriptor.wire;

				match Wire {
					Store::Foundation::Vocabulary::IPC::File_Exists => {
						Checks.extend(Exists::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File_Read_File => {
						Checks.extend(ReadFile::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File_Readdir => {
						Checks.extend(Readdir::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File_Realpath => {
						Checks.extend(Realpath::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File_Stat => {
						Checks.extend(Stat::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File_Write_File => {
						Checks.extend(WriteFile::Cases(&Dir, Wire).await);
					},

					Unknown => {
						Checks.push(Check::Gap(
							format!("{Unknown}/no-differential-oracle"),
							Unknown,
							"FileSystem",
							"no differential oracle is registered for this descriptor wire",
						));
					},
				}
			}

			Suite::new("FileSystem::Differential", "FileSystem", Checks)
		})
	}

	#[cfg(not(feature = "ReactorCommands"))]
	{
		Suite::new(
			"FileSystem::Differential",
			"FileSystem",
			vec![Check::Unsupported(
				"filesystem/differential-oracle",
				"FileSystem",
				"FileSystem",
				"ReactorCommands not compiled: no descriptor wires are available to compare",
			)],
		)
	}
}
