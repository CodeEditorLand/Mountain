//! # LibraryMountain::IPC::ReactorConformance::Test::FilesystemCertifies: every descriptor wire passes real filesystem checks

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::OracleKind::OracleKind;
use Reactor::Conformance::Suite::Suite;

#[test]
fn Fn() {
	let Filesystem: Suite = crate::IPC::ReactorConformance::Filesystem::Fn();

	assert_eq!(Filesystem.name, "FileSystem::Differential");

	assert_eq!(Filesystem.family, "FileSystem");

	assert!(Filesystem.is_behavioural());

	assert_eq!(Filesystem.oracle(), OracleKind::Behavioural);

	#[cfg(feature = "ReactorCommands")]
	{
		let Descriptors = crate::IPC::CommandDescriptor::All::File::Fn();

		// The table holds at least the six original context-free wires; new
		// descriptors are expected to carry their own oracle.
		assert!(Descriptors.len() >= 6);

		let Failures: Vec<String> = Filesystem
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

		assert!(Filesystem.is_exact());

		assert!(Filesystem.certifies());

		let Descriptor_Endpoints: BBTreeSet<&str> =
			Descriptors.iter().map(|Descriptor| Descriptor.wire).collect();

		assert_eq!(Descriptor_Endpoints.len(), Descriptors.len());

		let Covered_Endpoints: BBTreeSet<&str> = Filesystem
			.checks()
			.iter()
			.map(|Check| Check.endpoint.as_str())
			.collect();

		assert_eq!(Covered_Endpoints, Descriptor_Endpoints);

		assert!(
			Filesystem
				.checks()
				.iter()
				.all(|Check| Check.family == "FileSystem")
		);

		let Count = |Wire: &str| {
			Filesystem
				.checks()
				.iter()
				.filter(|Check| Check.endpoint == Wire)
				.count()
		};

		let mut Total = 0usize;

		for Wire in &Descriptor_Endpoints {
			let Wire_Checks: Vec<&Check> = Filesystem
				.checks()
				.iter()
				.filter(|Check| Check.endpoint == *Wire)
				.collect();

			assert!(
				Wire_Checks.len() >= 3,
				"{Wire} has only {} filesystem checks",
				Wire_Checks.len()
			);

			assert!(
				Wire_Checks.iter().all(|Check| Check.is_passed()),
				"{Wire} has a non-passing check"
			);

			let Names: BBTreeSet<&str> =
				Wire_Checks.iter().map(|Check| Check.name.as_str()).collect();

			assert_eq!(
				Names.len(),
				Wire_Checks.len(),
				"{Wire} has duplicate check names"
			);

			assert!(
				Wire_Checks.iter().all(|Check| Check.name.starts_with(*Wire)),
				"{Wire} check names must be namespaced by wire"
			);

			Total += Count(Wire);
		}

		assert_eq!(Total, Filesystem.len());

		// The required case families are present for the six original wires.
		let Has = |Wire: &str, Name: &str| {
			Filesystem
				.checks()
				.iter()
				.any(|Check| Check.endpoint == Wire && Check.name == Name)
		};

		for (Wire, Name) in [
			("file:readFile", "file:readFile/binary-bytes"),
			("file:readFile", "file:readFile/uri-object-input"),
			("file:readFile", "file:readFile/missing-path-argument"),
			("file:readFile", "file:readFile/missing-file"),
			("file:stat", "file:stat/file-metadata"),
			("file:stat", "file:stat/directory-metadata"),
			("file:stat", "file:stat/missing-path-argument"),
			("file:readdir", "file:readdir/directory-entries"),
			("file:readdir", "file:readdir/missing-path-argument"),
			("file:readdir", "file:readdir/missing-directory"),
			("file:exists", "file:exists/existing-file"),
			("file:exists", "file:exists/missing-file"),
			("file:exists", "file:exists/uri-object-input"),
			("file:exists", "file:exists/missing-path-argument"),
			("file:realpath", "file:realpath/existing-file"),
			("file:realpath", "file:realpath/missing-path-argument"),
			("file:realpath", "file:realpath/missing-file"),
			("file:writeFile", "file:writeFile/content-string-content"),
			("file:writeFile", "file:writeFile/content-byte-array-content"),
			("file:writeFile", "file:writeFile/content-base64-buffer-content"),
			("file:writeFile", "file:writeFile/content-empty-string-content"),
			("file:writeFile", "file:writeFile/missing-path-argument"),
			("file:writeFile", "file:writeFile/missing-content-argument"),
		] {
			assert!(Has(Wire, Name), "missing required case {Name}");
		}

		// New detached write wires must carry their success, error and edge
		// cases when present in the descriptor table.
		for (Wire, Names) in [
			(
				"file:delete",
				&[
					"file:delete/existing-file",
					"file:delete/recursive-directory",
					"file:delete/non-recursive-directory-refused",
					"file:delete/missing-path-argument",
				][..],
			),
			(
				"file:mkdir",
				&[
					"file:mkdir/creates-single-directory",
					"file:mkdir/creates-nested-recursively",
					"file:mkdir/missing-path-argument",
				][..],
			),
			(
				"file:rename",
				&[
					"file:rename/file-to-new-path",
					"file:rename/missing-source",
					"file:rename/missing-target-argument",
				][..],
			),
			(
				"file:move",
				&[
					"file:move/file-to-new-path",
					"file:move/missing-source",
					"file:move/missing-target-argument",
				][..],
			),
			(
				"file:copy",
				&[
					"file:copy/copies-file-bytes",
					"file:copy/overwrites-existing-target",
					"file:copy/missing-source-argument",
				][..],
			),
			(
				"file:cloneFile",
				&[
					"file:cloneFile/copies-file-bytes",
					"file:cloneFile/overwrites-existing-target",
					"file:cloneFile/missing-source-argument",
				][..],
			),
		] {
			if !Descriptor_Endpoints.contains(Wire) {
				continue;
			}

			for Name in Names {
				assert!(Has(Wire, Name), "missing required case {Name}");
			}
		}

		// The six original wires keep at least their original case counts.
		assert!(Count("file:readFile") >= 4);

		assert!(Count("file:stat") >= 4);

		assert!(Count("file:readdir") >= 3);

		assert!(Count("file:exists") >= 6);

		assert!(Count("file:realpath") >= 4);

		assert!(Count("file:writeFile") >= 8);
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

use bbtree::unsync::BBTreeSet;