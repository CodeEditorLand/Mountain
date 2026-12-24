//! # TrackTest::Derivation::Registration::StatesTheRegistrationPredicateAsAConjunction: Asserts `LanguageFeatures` matches `register_*_provider` as `All(Prefix, Suffix)`.

use crate::TrackTest::Support::Model::Model::Fn as Model;
use crate::Track::Predicate::Enum::Type as Predicate;
use crate::Track::Predicate::Evaluate;
use crate::Track::Predicate::Evaluation::Type as Evaluation;

/// Asserts `LanguageFeatures` matches `register_*_provider` as
/// `All(Prefix, Suffix)`, extracts it and cannot enumerate it.
#[test]
fn Fn() {
	let Model = Model();

	let LanguageFeatures = Model
		.Domain
		.iter()
		.find(|Each| Each.Name == "LanguageFeatures")
		.expect("LanguageFeatures must be a domain");

	assert_eq!(
		LanguageFeatures.Predicate,
		Predicate::All(vec![
			Predicate::Prefix("register_".to_string()),
			Predicate::Suffix("_provider".to_string()),
		])
	);

	assert!(LanguageFeatures.Extraction);

	assert!(!LanguageFeatures.Enumeration);

	assert_eq!(
		Evaluate::Fn(&LanguageFeatures.Predicate, "register_hover_provider"),
		Evaluation::True
	);

	assert_eq!(
		Evaluate::Fn(&LanguageFeatures.Predicate, "unregister_hover_provider"),
		Evaluation::False
	);
}
