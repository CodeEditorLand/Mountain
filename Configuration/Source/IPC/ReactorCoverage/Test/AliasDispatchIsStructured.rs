//! # LibraryMountain::IPC::ReactorCoverage::Test::AliasDispatchIsStructured: native alias target returns a structured error
//!
//! ## Contract
//!
//! - `localFilesystem:stat` MUST classify as `Alias("file")`.
//! - `Dispatch::Alias::Fn("localFilesystem:stat", "file", &[], flags)` MUST NOT
//!   re-enter the dispatcher; it MUST return a structured error naming the
//!   original method, the normalized wire `file:stat`, the alias target and
//!   `route=Alias`, and record a gap.
//!
//! ## Limits
//!
//! - Ext-host alias targets (`localGit` -> `git`) require a live Vine
//!   connection and are not exercised here.

use Reactor::Coverage::Decision;

use crate::IPC::ReactorCoverage::{Dispatch, Gap, Plan, Shape};

#[tokio::test]
async fn Fn() {

	let command = "localFilesystem:stat";

	let flags = Shape::Flags::Fn(command);

	let classification = Plan::Current::Fn().classify(command, flags);

	assert_eq!(classification.decision(), Decision::Alias("file"));

	let before = Gap::Ring::Fn().total();

	let error = Dispatch::Alias::Fn(command, "file", &[], flags)
		.await
		.expect_err("a native alias target must return a structured error");

	assert!(error.contains("IPC coverage alias"));

	assert!(error.contains("localFilesystem:stat"));

	assert!(error.contains("file:stat"));

	assert!(error.contains("route=Alias"));

	assert!(error.contains("gap_total="));

	assert!(Gap::Ring::Fn().total() > before);

	assert_eq!(Gap::Ring::Fn().count(command), 1);

	assert_eq!(Gap::Ring::Fn().route(command), Some(Decision::Alias("file")));
}
