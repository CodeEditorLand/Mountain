//! # LibraryMountain::IPC::ReactorConformance::Test::RuntimeTemps: temp fixtures are absolute, unique and removed on drop

use crate::IPC::ReactorConformance::Runtime::{Run, TempDirectory};

#[test]
fn Fn() {

	let Dir = TempDirectory::Fn("cleanup");

	let Path = Dir.path().to_path_buf();

	assert!(
		Path.is_absolute(),

		"temp directory must be absolute: {}",

		Path.display()
	);

	assert!(Path.exists());

	let Marker = Dir.join("marker.txt");

	std::fs::write(&Marker, b"marker").expect("write marker");

	assert_eq!(std::fs::read(&Marker).expect("read marker"), b"marker");

	assert!(Dir.text().contains("land-reactor-conformance"));

	assert!(Dir.join_text("other.txt").ends_with("other.txt"));

	drop(Dir);

	assert!(
		!Path.exists(),

		"TempDirectory must remove its tree on drop: {}",

		Path.display()
	);

	// Two temp directories stay distinct even with the same tag.
	let A = TempDirectory::Fn("same-tag");

	let B = TempDirectory::Fn("same-tag");

	let A_Path = A.path().to_path_buf();

	let B_Path = B.path().to_path_buf();

	assert_ne!(A.path(), B.path());

	assert!(A.path().is_absolute());

	assert!(B.path().is_absolute());

	assert!(A.path().exists());

	assert!(B.path().exists());

	// Run drives real async filesystem work on the shared runtime.
	let Bytes = Run(async {
		tokio::fs::write(A.join("async.txt"), b"async")
			.await
			.expect("write async fixture");

		tokio::fs::read(A.join("async.txt")).await.expect("read async fixture")
	});

	assert_eq!(Bytes, b"async");

	drop(A);

	assert!(!A_Path.exists());

	assert!(B.path().exists());

	drop(B);

	assert!(!B_Path.exists());
}
