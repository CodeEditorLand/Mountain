//! # LibraryMountain::IPC::ReactorCodecs::Test::ArgValidation: positional, named and result validation
//!
//! ## Contract
//!
//! - `Validate_Args` enforces required, optional and rest parameters and
//!   reports structured arity and shape errors with argument paths.
//! - `Validate_Named_Args` validates parameters by name, ignores unknown keys
//!   and validates rest parameters as arrays.
//! - `Validate_Result` validates against the return shape.
//! - `CallCodec` is the same validation surface as `MethodCodec`.
//!
//! ## Limits
//!
//! - Synthetic methods only; canonical methods are covered by the sibling
//!   suites.

use Reactor::{Codec::Shape, Schema::ReturnKind};

use serde_json::{Map, Value, json};

use super::super::{CallCodec, MethodCodec, ParamCodec};

/// Build one parameter codec.
fn Param(Name:&str, Shape:Shape, Optional:bool, Rest:bool) -> ParamCodec {

	ParamCodec {
		name:Name.to_string(),

		shape:Shape,

		optional:Optional,

		rest:Rest,
	}
}

/// Build a synthetic method codec.
fn Make_Method(Params:Vec<ParamCodec>, Returns:Shape) -> MethodCodec {

	MethodCodec {
		id:"test.call".to_string(),

		params:Params,

		returns:Returns,

		return_kind:ReturnKind::Value,
	}
}

/// Build a JSON object map from a value.
fn Map_Of(Value:Value) -> Map<String, Value> {

	Value.as_object().cloned().expect("object literal")
}

/// A path from string segments.
fn Path(Segments:&[&str]) -> Vec<String> {

	Segments.iter().map(|Segment| Segment.to_string()).collect()
}

#[test]
fn Validate_Args_Required_Optional_And_Rest() {

	let Method = Make_Method(
		vec![
			Param("a", Shape::String, false, false),

			Param("b", Shape::Number, true, false),

			Param("rest", Shape::Array(Box::new(Shape::String)), false, true),
		],

		Shape::Any,
	);

	assert_eq!(Method.Min_Args(), 1);

	assert_eq!(Method.Max_Args(), None);

	assert!(Method.Find_Param("a").is_some());

	assert!(Method.Find_Param("missing").is_none());

	// Required only.
	assert!(Method.Validate_Args(&[json!("x")]).is_ok());

	// Required plus optional.
	assert!(Method.Validate_Args(&[json!("x"), json!(1)]).is_ok());

	// Rest consumes every remaining argument.
	assert!(
		Method
			.Validate_Args(&[json!("x"), json!(1), json!("y"), json!("z")])
			.is_ok()
	);

	// Too few arguments: arity error at `args` naming the missing parameter.
	let Error = Method.Validate_Args(&[]).unwrap_err();

	assert_eq!(Error.path, Path(&["args"]));

	assert_eq!(Error.expected, "at least 1 argument");

	assert_eq!(Error.actual, "0 arguments");

	assert_eq!(Error.message, "missing required argument \"a\"");

	assert_eq!(
		Error.to_string(),

		"at args: expected at least 1 argument, got 0 arguments: missing required argument \"a\""
	);

	// Wrong required type.
	let Error = Method.Validate_Args(&[json!(1)]).unwrap_err();

	assert_eq!(Error.path, Path(&["args", "[0]"]));

	assert_eq!(Error.expected, "string");

	assert_eq!(Error.actual, "1");

	// Wrong optional type when present.
	let Error = Method.Validate_Args(&[json!("x"), json!("no")]).unwrap_err();

	assert_eq!(Error.path, Path(&["args", "[1]"]));

	assert_eq!(Error.expected, "number");

	assert_eq!(Error.actual, "\"no\"");

	// Rest element validation uses the array element shape.
	let Error = Method
		.Validate_Args(&[json!("x"), json!(1), json!("y"), json!(2)])
		.unwrap_err();

	assert_eq!(Error.path, Path(&["args", "[3]"]));

	assert_eq!(Error.expected, "string");

	assert_eq!(Error.actual, "2");

	// A non-array rest type validates each remaining value against the shape.
	let Scalar_Rest = Make_Method(
		vec![Param("rest", Shape::Number, false, true)],

		Shape::Any,
	);

	assert!(Scalar_Rest.Validate_Args(&[]).is_ok());

	assert!(Scalar_Rest.Validate_Args(&[json!(1), json!(2)]).is_ok());

	let Error =
		Scalar_Rest.Validate_Args(&[json!(1), json!("two")]).unwrap_err();

	assert_eq!(Error.path, Path(&["args", "[1]"]));

	assert_eq!(Error.expected, "number");
}

#[test]
fn Validate_Args_Arity_Errors() {

	let Fixed = Make_Method(
		vec![
			Param("a", Shape::String, false, false),

			Param("b", Shape::Number, false, false),
		],

		Shape::Any,
	);

	assert_eq!(Fixed.Min_Args(), 2);

	assert_eq!(Fixed.Max_Args(), Some(2));

	assert!(Fixed.Validate_Args(&[json!("x"), json!(1)]).is_ok());

	let Error = Fixed.Validate_Args(&[]).unwrap_err();

	assert_eq!(Error.expected, "at least 2 arguments");

	assert_eq!(Error.actual, "0 arguments");

	assert_eq!(Error.message, "missing required argument \"a\"");

	let Error = Fixed.Validate_Args(&[json!("x")]).unwrap_err();

	assert_eq!(Error.expected, "at least 2 arguments");

	assert_eq!(Error.actual, "1 argument");

	assert_eq!(Error.message, "missing required argument \"b\"");

	let Error =
		Fixed.Validate_Args(&[json!("x"), json!(1), json!(2)]).unwrap_err();

	assert_eq!(Error.path, Path(&["args"]));

	assert_eq!(Error.expected, "at most 2 arguments");

	assert_eq!(Error.actual, "3 arguments");

	assert!(Error.message.contains("too many arguments"));

	assert_eq!(
		Error.to_string(),

		"at args: expected at most 2 arguments, got 3 arguments: too many arguments: expected at most 2, got 3"
	);

	// No parameters: only the empty call is valid.
	let Nullary = Make_Method(Vec::new(), Shape::Any);

	assert_eq!(Nullary.Min_Args(), 0);

	assert_eq!(Nullary.Max_Args(), Some(0));

	assert!(Nullary.Validate_Args(&[]).is_ok());

	let Error = Nullary.Validate_Args(&[json!(1)]).unwrap_err();

	assert_eq!(Error.expected, "at most 0 arguments");

	assert_eq!(Error.actual, "1 argument");

	// All-optional parameters: empty call is valid.
	let Optional = Make_Method(
		vec![
			Param("a", Shape::String, true, false),

			Param("b", Shape::Number, true, false),
		],

		Shape::Any,
	);

	assert_eq!(Optional.Min_Args(), 0);

	assert_eq!(Optional.Max_Args(), Some(2));

	assert!(Optional.Validate_Args(&[]).is_ok());

	assert!(Optional.Validate_Args(&[json!("x")]).is_ok());

	assert!(Optional.Validate_Args(&[json!("x"), json!(1)]).is_ok());

	assert!(Optional.Validate_Args(&[json!(1)]).is_err());

	assert!(Optional.Validate_Args(&[json!("x"), json!(1), json!(2)]).is_err());

	// A required parameter after an optional one is still enforced.
	let Trailing_Required = Make_Method(
		vec![
			Param("a", Shape::String, true, false),

			Param("b", Shape::Number, false, false),
		],

		Shape::Any,
	);

	assert_eq!(Trailing_Required.Min_Args(), 1);

	assert!(Trailing_Required.Validate_Args(&[json!("x"), json!(1)]).is_ok());

	let Error = Trailing_Required.Validate_Args(&[]).unwrap_err();

	assert_eq!(Error.message, "missing required argument \"b\"");

	let Error = Trailing_Required.Validate_Args(&[json!("x")]).unwrap_err();

	assert_eq!(Error.path, Path(&["args", "[1]"]));

	assert_eq!(Error.expected, "number");

	assert_eq!(Error.actual, "missing");

	assert_eq!(Error.message, "missing required argument \"b\"");
}

#[test]
fn Validate_Named_Args_And_Result() {

	let Returns = Shape::Parse("{ ok: boolean; count?: number }");

	let Method = Make_Method(
		vec![
			Param("a", Shape::String, false, false),

			Param("b", Shape::Number, true, false),

			Param("rest", Shape::Array(Box::new(Shape::String)), false, true),
		],

		Returns,
	);

	assert!(Method.Validate_Named_Args(&Map_Of(json!({"a": "x"}))).is_ok());

	assert!(
		Method.Validate_Named_Args(&Map_Of(json!({"a": "x", "b": 1}))).is_ok()
	);

	// Unknown named keys are ignored.
	assert!(
		Method
			.Validate_Named_Args(&Map_Of(json!({"a": "x", "extra": true})))
			.is_ok()
	);

	// Rest parameter present as an array of element values.
	assert!(
		Method
			.Validate_Named_Args(&Map_Of(json!({"a": "x", "rest": ["y", "z"]})))
			.is_ok()
	);

	assert!(
		Method
			.Validate_Named_Args(&Map_Of(json!({"a": "x", "rest": []})))
			.is_ok()
	);

	let Error = Method.Validate_Named_Args(&Map_Of(json!({}))).unwrap_err();

	assert_eq!(Error.path, Path(&["a"]));

	assert_eq!(Error.expected, "string");

	assert_eq!(Error.actual, "missing");

	assert_eq!(Error.message, "missing required argument \"a\"");

	let Error =
		Method.Validate_Named_Args(&Map_Of(json!({"a": 1}))).unwrap_err();

	assert_eq!(Error.path, Path(&["a"]));

	assert_eq!(Error.expected, "string");

	let Error = Method
		.Validate_Named_Args(&Map_Of(json!({"a": "x", "b": "no"})))
		.unwrap_err();

	assert_eq!(Error.path, Path(&["b"]));

	assert_eq!(Error.expected, "number");

	let Error = Method
		.Validate_Named_Args(&Map_Of(json!({"a": "x", "rest": ["y", 2]})))
		.unwrap_err();

	assert_eq!(Error.path, Path(&["rest", "[1]"]));

	assert_eq!(Error.expected, "string");

	let Error = Method
		.Validate_Named_Args(&Map_Of(json!({"a": "x", "rest": "y"})))
		.unwrap_err();

	assert_eq!(Error.path, Path(&["rest"]));

	assert_eq!(Error.expected, "string[]");

	assert_eq!(Error.actual, "string");

	assert!(Error.message.contains("must be an array"));

	// Result validation against the object return shape.
	assert!(Method.Validate_Result(&json!({"ok": true})).is_ok());

	assert!(Method.Validate_Result(&json!({"ok": true, "count": 1})).is_ok());

	let Error = Method.Validate_Result(&json!({"ok": "yes"})).unwrap_err();

	assert_eq!(Error.path, Path(&["ok"]));

	assert_eq!(Error.expected, "boolean");

	assert_eq!(Error.actual, "\"yes\"");

	let Error = Method.Validate_Result(&json!({})).unwrap_err();

	assert_eq!(Error.path, Path(&["ok"]));

	assert_eq!(Error.actual, "missing");

	let Error = Method.Validate_Result(&json!([])).unwrap_err();

	assert_eq!(Error.path, Vec::<String>::new());

	let Error =
		Method.Validate_Result(&json!({"count": "1", "ok": true})).unwrap_err();

	assert_eq!(Error.path, Path(&["count"]));

	assert_eq!(Error.expected, "number");

	// The `CallCodec` alias exposes the same validation surface.
	fn Accepts_Call(Codec:&CallCodec, Args:&[Value]) -> bool {
		Codec.Validate_Args(Args).is_ok()
	}

	assert!(Accepts_Call(&Method, &[json!("x")]));

	assert!(!Accepts_Call(&Method, &[json!(1)]));
}

#[test]
fn Opaque_Parameters_Accept_Any_Value() {

	let Method = Make_Method(
		vec![
			Param("any", Shape::Any, false, false),

			Param("unknown", Shape::Unknown, false, false),

			Param("uri", Shape::UnknownNamed("Uri".to_string()), false, false),

			Param(
				"thenable",

				Shape::Thenable(Box::new(Shape::String)),

				false,

				false,
			),

			Param(
				"callback",

				Shape::Function(vec![Shape::String], Box::new(Shape::Void)),

				false,

				false,
			),
		],

		Shape::Unknown,
	);

	for Value in
		[json!(null), json!(true), json!(1), json!("x"), json!([]), json!({})]
	{
		let Args = vec![
			Value.clone(),

			Value.clone(),

			Value.clone(),

			Value.clone(),

			Value.clone(),
		];

		assert!(Method.Validate_Args(&Args).is_ok(), "value: {Value}");
	}

	// The unknown return shape also accepts anything.
	assert!(Method.Validate_Result(&json!({"any": true})).is_ok());
}
