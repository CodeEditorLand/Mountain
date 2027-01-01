//! # TrackTest::Observation::ResolvesTheUpstreamIdentityOfEachRegistration: upstream capability invariants
//!
//! ## Contract
//!
//! - Capability lookup resolves every derived provider row against the pinned
//!   Editor, or skips when the sibling checkout is absent.
//! - Every resolved row carries a non-empty kind; a resolved API method is read
//!   from the upstream source (it names a `register*` method and carries
//!   evidence naming the upstream file), never assembled from the kind.
//! - At least one registration resolves to an upstream API on a present
//!   checkout; a present checkout that resolves nothing fails.
//!
//! ## Limits
//!
//! - The exact upstream method names and evidence text are owned by the pinned
//!   Editor and the capability derivation; not pinned here.

/// Asserts resolved capabilities are well-formed and sourced from upstream.
#[test]
fn Fn() {
	// The pinned Editor is a sibling checkout, not a build input: a build
	// without it cannot answer this question, and says so instead of guessing.
	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::Wire::Capability::Surface::Const).exists()
	{
		return;
	}

	let Rows = match crate::Protocol::Wire::Capability::Fn::Fn(
		&Editor,
		&Model().Provider,
	) {
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the surface must be readable:\n{}", Each.join("\n"))
		},
	};

	assert!(!Rows.is_empty());

	for Each in &Rows {
		assert!(!Each.Kind.is_empty());

		if let Some(API) = Each.API.as_deref() {
			assert!(
				API.starts_with("register"),
				"unexpected API method: {API}"
			);

			let Evidence = Each.Evidence.as_deref().unwrap_or_else(|| {
				panic!("{} resolved without evidence", Each.Kind)
			});

			assert!(!Evidence.is_empty());

			assert!(
				Evidence.contains(".ts"),
				"evidence must name a source file: {Evidence}"
			);
		}
	}

	assert!(
		Rows.iter().any(|Each| Each.API.is_some()),
		"a present upstream checkout must resolve at least one registration"
	);
}

use crate::TrackTest::Support::Model::{Model::Fn as Model, Root::Fn as Root};
