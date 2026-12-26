//! # LibraryMountain::IPC::ReactorConformance::Test::FilesystemCertifies: six descriptor wires pass real differential filesystem checks

use std::collections::BTreeSet;

use Reactor::Conformance::{Check, OracleKind, Suite};

#[test]
fn Fn() {
	let Filesystem:Suite = crate::IPC::ReactorConformance::Filesystem::Fn();

	assert_eq!(Filesystem.name, "FileSystem::Differential");

	assert_eq!(Filesystem.family, "FileSystem");

	assert!(Filesystem.is_behavioural());

	assert_eq!(Filesystem.oracle(), OracleKind::Behavioural);

	#[cfg(feature = "ReactorCommands")]
	{
		let Descriptors = crate::IPC::ReactorCommands::Descriptor::All::Fn();

		assert_eq!(Descriptors.len(), 6);

		let Failures:Vec<String> = Filesystem
			.checks()
			.iter()
			.filter(|Check| !Check.is_passed())
			.map(|Check| format!("{} => {:?}", Check.name, Check.verdict))
			.collect();

		assert!(
			Failures.is_empty(),
			"filesystem differential failures: {Failures:#?}"
		);

		assert_eq!(Filesystem.failed(), 0);

		assert_eq!(Filesystem.unsupported(), 0);

		assert_eq!(Filesystem.gaps(), 0);

		assert_eq!(Filesystem.passed(), Filesystem.len());

		assert_eq!(Filesystem.len(), 29);

		assert!(Filesystem.is_exact());

		assert!(Filesystem.certifies());

		let Descriptor_Surfaces:BTreeSet<&str> =
			Descriptors.iter().map(|Descriptor| Descriptor.wire).collect();

		assert_eq!(Descriptor_Surfaces.len(), 6);

		let Covered_Surfaces:BTreeSet<&str> = Filesystem
			.checks()
			.iter()
			.map(|Check| Check.surface.as_str())
			.collect();

		assert_eq!(Covered_Surfaces, Descriptor_Surfaces);

		assert!(
			Filesystem
				.checks()
				.iter()
				.all(|Check| Check.family == "FileSystem")
		);

		for Wire in &Descriptor_Surfaces {
			let Wire_Checks:Vec<&Check> = Filesystem
				.checks()
				.iter()
				.filter(|Check| Check.surface == *Wire)
				.collect();

			assert!(
				Wire_Checks.len() >= 3,
				"{Wire} has only {} differential checks",
				Wire_Checks.len()
			);

			assert!(
				Wire_Checks.iter().all(|Check| Check.is_passed()),
				"{Wire} has a non-passing check"
			);

			let Names:BTreeSet<&str> =
				Wire_Checks.iter().map(|Check| Check.name.as_str()).collect();

			assert_eq!(
				Names.len(),
				Wire_Checks.len(),
				"{Wire} has duplicate check names"
			);

			assert!(
				Wire_Checks.iter().all(|Check| Check.name.starts_with(Wire)),
				"{Wire} check names must be namespaced by wire"
			);
		}

		let Count = |Wire:&str| {
			Filesystem
				.checks()
				.iter()
				.filter(|Check| Check.surface == Wire)
				.count()
		};

		assert_eq!(Count("file:readFile"), 4);

		assert_eq!(Count("file:stat"), 4);

		assert_eq!(Count("file:readdir"), 3);

		assert_eq!(Count("file:exists"), 6);

		assert_eq!(Count("file:realpath"), 4);

		assert_eq!(Count("file:writeFile"), 8);

		assert_eq!(
			Count("file:readFile")
				+ Count("file:stat")
				+ Count("file:readdir")
				+ Count("file:exists")
				+ Count("file:realpath")
				+ Count("file:writeFile"),
			29
		);

		// The required case families are present for every wire.
		let Has = |Wire:&str, Name:&str| {
			Filesystem
				.checks()
				.iter()
				.any(|Check| Check.surface == Wire && Check.name == Name)
		};

		assert!(Has("file:readFile", "file:readFile/binary-bytes"));

		assert!(Has("file:readFile", "file:readFile/uri-object-input"));

		assert!(Has("file:readFile", "file:readFile/missing-path-argument"));

		assert!(Has("file:readFile", "file:readFile/missing-file"));

		assert!(Has("file:stat", "file:stat/file-metadata"));

		assert!(Has("file:stat", "file:stat/directory-metadata"));

		assert!(Has("file:stat", "file:stat/missing-path-argument"));

		assert!(Has("file:readdir", "file:readdir/directory-entries"));

		assert!(Has("file:readdir", "file:readdir/missing-path-argument"));

		assert!(Has("file:readdir", "file:readdir/missing-directory"));

		assert!(Has("file:exists", "file:exists/existing-file"));

		assert!(Has("file:exists", "file:exists/missing-file"));

		assert!(Has("file:exists", "file:exists/uri-object-input"));

		assert!(Has("file:exists", "file:exists/missing-path-argument"));

		assert!(Has("file:realpath", "file:realpath/existing-file"));

		assert!(Has("file:realpath", "file:realpath/missing-path-argument"));

		assert!(Has("file:realpath", "file:realpath/missing-file"));

		assert!(Has("file:writeFile", "file:writeFile/content-string-content"));

		assert!(Has(
			"file:writeFile",
			"file:writeFile/content-byte-array-content"
		));

		assert!(Has(
			"file:writeFile",
			"file:writeFile/content-base64-buffer-content"
		));

		assert!(Has(
			"file:writeFile",
			"file:writeFile/content-empty-string-content"
		));

		assert!(Has("file:writeFile", "file:writeFile/missing-path-argument"));

		assert!(Has(
			"file:writeFile",
			"file:writeFile/missing-content-argument"
		));
	}

	#[cfg(not(feature = "ReactorCommands"))]
	{
		assert_eq!(Filesystem.len(), 1);

		assert!(Filesystem.checks()[0].is_unsupported());

		assert_eq!(Filesystem.unsupported(), 1);

		assert_eq!(Filesystem.passed(), 0);

		assert!(!Filesystem.is_exact());

		assert!(!Filesystem.certifies());
	}
}
