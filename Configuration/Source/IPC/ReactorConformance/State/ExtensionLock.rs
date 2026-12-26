//! # LibraryMountain::IPC::ReactorConformance::State::ExtensionLock: extension-lock reactor checks
//!
//! ## Contract
//!
//! - With `ReactorExtensionLock`, exercises the real `extensionLock:acquire`
//!   and `extensionLock:release` handlers: first acquire succeeds and releases,
//!   a second request for the same extension waits until release, releasing an
//!   unknown request is a no-op and missing arguments return parameter errors.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Extension ids are unique per check (`process id` plus a monotonic counter)
//!   so the process-global actor table cannot collide with other suites; every
//!   acquired lock is released before the check ends.
//! - Timing bounds are generous (one second) to avoid flakiness on slow CI.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ExtensionLock` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorExtensionLock")]
	{
		use std::{
			sync::atomic::{AtomicU64, Ordering},
			time::Duration,
		};

		use serde_json::{Value, json};

		use crate::IPC::{
			ReactorConformance::Runtime::Run,
			WindServiceHandlers::ExtensionManagement::ExtensionLock::{
				Acquire::Dispatch::Fn::Fn as Acquire,
				Release::Fn::Fn as Release,
			},
		};

		use super::Check::Fn as Verify;

		let Family = "ExtensionLock";

		let AcquireSurface = "ExtensionLock::Acquire";

		let ReleaseSurface = "ExtensionLock::Release";

		let Unique = || {
			static NEXT:AtomicU64 = AtomicU64::new(0);

			format!(
				"conformance.ext.{}.{}",

				std::process::id(),

				NEXT.fetch_add(1, Ordering::Relaxed)
			)
		};

		let Request = |Extension:&str, RequestID:&str| -> Vec<Value> {
			vec![json!(RequestID), json!(Extension)]
		};

		Suite::new(
			"State::ExtensionLock",

			Family,

			vec![
				Verify(
					"first-acquire-succeeds-and-release-frees",

					AcquireSurface,

					Family,

					|| {
						let Extension = Unique();

						Run(async {
							let Holder = format!("holder-{}", Extension);

							let Next = format!("next-{}", Extension);

							assert!(
								Acquire(Request(&Extension, &Holder))
									.await
									.is_ok()
							);

							assert!(Release(vec![json!(Holder)]).await.is_ok());

							// The lock is free again after release.
							assert!(
								tokio::time::timeout(
									Duration::from_secs(1),

									Acquire(Request(&Extension, &Next)),
								)
								.await
								.expect("acquire after release")
								.is_ok()
							);

							assert!(Release(vec![json!(Next)]).await.is_ok());
						});
					},
				),

				Verify(
					"second-acquire-waits-until-release",

					AcquireSurface,

					Family,

					|| {
						let Extension = Unique();

						Run(async {
							let Holder = format!("holder-{}", Extension);

							let Waiter = format!("waiter-{}", Extension);

							let Fresh = format!("fresh-{}", Extension);

							assert!(
								Acquire(Request(&Extension, &Holder))
									.await
									.is_ok()
							);

							// A second request must wait while the lock is
							// held.
							let Waited = tokio::time::timeout(
								Duration::from_millis(100),

								Acquire(Request(&Extension, &Waiter)),
							)
							.await;

							assert!(
								Waited.is_err(),

								"second acquire must wait while the lock is held"
							);

							assert!(Release(vec![json!(Holder)]).await.is_ok());

							// After release the queued request is granted.
							assert!(
								tokio::time::timeout(
									Duration::from_secs(1),

									Acquire(Request(&Extension, &Fresh)),
								)
								.await
								.expect("queued acquire after release")
								.is_ok()
							);

							assert!(Release(vec![json!(Fresh)]).await.is_ok());
						});
					},
				),

				Verify(
					"unknown-release-is-a-noop",

					ReleaseSurface,

					Family,

					|| {
						let Extension = Unique();

						Run(async {
							let Noop = format!("never-held-{}", Extension);

							let Holder = format!("after-noop-{}", Extension);

							assert!(Release(vec![json!(Noop)]).await.is_ok());

							assert!(
								Acquire(Request(&Extension, &Holder))
									.await
									.is_ok()
							);

							// Releasing an unknown request must not drop the
							// real holder's lock.
							assert!(Release(vec![json!(Noop)]).await.is_ok());

							assert!(Release(vec![json!(Holder)]).await.is_ok());
						});
					},
				),

				Verify(
					"missing-arguments-return-parameter-errors",

					AcquireSurface,

					Family,

					|| {
						Run(async {
							assert!(Acquire(Vec::new()).await.is_err());

							assert!(
								Acquire(vec![json!("only-request-id")])
									.await
									.is_err()
							);

							assert!(Release(Vec::new()).await.is_err());
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorExtensionLock"))]
	{
		Unsupported(
			"State::ExtensionLock",

			"ExtensionLock",

			"ReactorExtensionLock",
		)
	}
}
