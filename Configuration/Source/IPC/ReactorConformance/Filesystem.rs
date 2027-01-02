//! # LibraryMountain::IPC::ReactorConformance::Filesystem: differential filesystem conformance suite
//!
//! ## Contract
//!
//! - `Fn()` builds one behavioural `Suite` named `"FileSystem::Differential"`
//!   for family `"FileSystem"`.
//! - With `ReactorCommands` compiled, the suite iterates
//!   `CommandDescriptor::All::File::Fn()` in table order (strict ascending wire
//!   order) and appends the cases registered for each wire. A descriptor wire
//!   with no registered cases appends a `Gap` check so it can never be
//!   certified `Exact`.
//! - For the six context-free wires (`file:exists`, `file:readFile`,
//!   `file:readdir`, `file:realpath`, `file:stat`, `file:writeFile`) each case
//!   compares the native handler with
//!   `CommandRuntime::Dispatch::Try::Fn::<Slice::File>` and records `Passed`
//!   only on exact outcome parity (metadata shape, size, type and bytes for
//!   writes).
//! - For the six detached write wires (`file:cloneFile`, `file:copy`,
//!   `file:delete`, `file:mkdir`, `file:move`, `file:rename`) the native
//!   handlers require an `ApplicationRunTime`, which this in-process suite
//!   cannot construct. Each case calls the detached fast path and checks its
//!   outcome and filesystem side effects against the documented native contract
//!   (success value, resulting bytes/existence, exact argument errors and
//!   OS-failure prefixes).
//! - Without `ReactorCommands` compiled, the suite holds one `Unsupported`
//!   check naming the missing feature.
//!
//! ## Limits
//!
//! - For the six context-free wires the native handlers are the oracle; the
//!   suite detects drift between the two paths but does not independently
//!   specify expected results. For the six detached write wires the documented
//!   native contract is the oracle; the native handler itself is not invoked.
//! - Fixtures live under a unique `Runtime::TempDirectory` removed when the
//!   suite finishes; cases never depend on the current working directory.

#[cfg(feature = "ReactorCommands")]
mod Compare;

#[cfg(feature = "ReactorCommands")]
mod CloneFile;

#[cfg(feature = "ReactorCommands")]
mod Copy;

#[cfg(feature = "ReactorCommands")]
mod Delete;

#[cfg(feature = "ReactorCommands")]
mod Detached;

#[cfg(feature = "ReactorCommands")]
mod Exists;

#[cfg(feature = "ReactorCommands")]
mod Mkdir;

#[cfg(feature = "ReactorCommands")]
mod Move;

#[cfg(feature = "ReactorCommands")]
mod ReadFile;

#[cfg(feature = "ReactorCommands")]
mod Readdir;

#[cfg(feature = "ReactorCommands")]
mod Realpath;

#[cfg(feature = "ReactorCommands")]
mod Relocate;

#[cfg(feature = "ReactorCommands")]
mod Rename;

#[cfg(feature = "ReactorCommands")]
mod Stat;

#[cfg(feature = "ReactorCommands")]
mod WriteFile;

/// Builds the differential filesystem conformance suite.
pub fn Fn() -> Suite {
	#[cfg(feature = "ReactorCommands")]
	{
		super::Runtime::Run(async {
			let Dir = super::Runtime::TempDirectory::Fn("filesystem");

			let mut Checks: Vec<Check> = Vec::new();

			for Descriptor in crate::IPC::CommandDescriptor::All::File::Fn() {
				let Wire = Descriptor.wire;

				match Wire {
					Store::Foundation::Vocabulary::IPC::File::Clone_File::Const => {
						Checks.extend(CloneFile::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Copy::Const => {
						Checks.extend(Copy::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Delete::Const => {
						Checks.extend(Delete::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Exists::Const => {
						Checks.extend(Exists::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Mkdir::Const => {
						Checks.extend(Mkdir::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Move::Const => {
						Checks.extend(Move::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Read_File::Const => {
						Checks.extend(ReadFile::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Readdir::Const => {
						Checks.extend(Readdir::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Realpath::Const => {
						Checks.extend(Realpath::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Rename::Const => {
						Checks.extend(Rename::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Stat::Const => {
						Checks.extend(Stat::Cases(&Dir, Wire).await);
					},

					Store::Foundation::Vocabulary::IPC::File::Write_File::Const => {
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

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;
