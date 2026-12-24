//! # TrackTest::Predicate::Forms::AcceptsAPrefixOnTheMethodBinding: Asserts `MethodName.starts_with` becomes `Prefix`.

/// Asserts `MethodName.starts_with` becomes `Prefix`.
#[test]
fn Fn() {
	assert_eq!(
		Forms::Fn::Fn(&Expression(r#"MethodName.starts_with("register_")"#)),
		Predicate::Prefix("register_".to_string())
	);
}

use crate::TrackTest::Support::Parse::Expression::Fn as Expression;
use crate::Track::Predicate::Enum::Type as Predicate;
use crate::Track::Predicate::Forms;
