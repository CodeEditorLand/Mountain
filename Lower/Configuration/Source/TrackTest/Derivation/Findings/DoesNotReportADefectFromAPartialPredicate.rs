//! # TrackTest::Derivation::Findings::DoesNotReportADefectFromAPartialPredicate: Asserts a domain whose predicate was not fully extracted reports no unclaimed handler.

/// Asserts a domain whose predicate was not fully extracted reports no
/// unclaimed handler.
#[test]
fn Fn() {

	let Model = Model();

	for Each in &Model.Domain {
		match Each.Extraction {
			true => {},

			false => {
				assert!(
					Each.Unclaimed.is_empty(),

					"{} was not fully read and must not report an unclaimed \
					 handler",
					Each.Name
				);
			},
		}
	}
}

use crate::TrackTest::Support::Model::Model::Fn as Model;
