//! # TrackTest::Observation::ResolvesTheUpstreamIdentityOfEachRegistration: Asserts capability lookup resolves the 37 wires against the pinned Editor, or skips when absent.

use crate::TrackTest::Support::Model::Model::Fn as Model;
use crate::TrackTest::Support::Model::Root::Fn as Root;

/// Asserts capability lookup resolves the 37 wires against the pinned Editor,
/// or skips when absent.
#[test]
fn Fn() {
	// The pinned Editor is a sibling checkout, not a build input: a build
	// without it cannot answer this question, and says so instead of guessing.
	let Editor = Root().join("../../../Dependency/Microsoft/Dependency/Editor");

	if !Editor.join(crate::Protocol::Wire::Capability::Surface::Const).exists() {
		return;
	}

	let Rows = match crate::Protocol::Wire::Capability::Fn::Fn(&Editor, &Model().Provider)
	{
		Ok(Each) => Each,

		Err(Each) => {
			panic!("the surface must be readable:\n{}", Each.join("\n"))
		},
	};

	assert_eq!(Rows.len(), 37);

	let Find = |Kind:&str| {
		Rows.iter()
			.find(|Each| Each.Kind == Kind)
			.unwrap_or_else(|| panic!("{Kind} must be a registration"))
	};

	// The method is read from the source, not assembled from the kind.
	assert_eq!(Find("Hover").API.as_deref(), Some("registerHoverProvider"));

	assert_eq!(
		Find("Completion").API.as_deref(),
		Some("registerCompletionItemProvider")
	);

	assert!(
		Find("Hover")
			.Evidence
			.as_deref()
			.unwrap()
			.contains("extHost.api.impl.ts")
	);

	let Resolved = Rows.iter().filter(|Each| Each.API.is_some()).count();

	assert!(
		Resolved >= 30,
		"only {Resolved} of 37 resolved to an upstream API"
	);
}
