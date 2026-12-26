//! # LibraryMountain::IPC::ReactorCodecs::Test::CanonicalCodecs: every signed canonical descriptor
//!
//! ## Contract
//!
//! - Every canonical descriptor with a signature has exactly one method codec;
//!   the count equals `SchemaSummary::with_signature` and the id sets agree.
//! - Codecs are sorted by id, `find` agrees with iteration, and each codec's
//!   parameter names/flags, return shape and return kind match its signature.
//! - Every parameter and return shape round-trips through
//!   `Shape::Describe`/`Shape::Parse` without panicking.
//! - Summary counts agree with an independent recomputation and render as
//!   sorted `key=value` lines.
//! - Generated valid arguments, named arguments and return samples validate for
//!   every method; empty and null arguments never panic.
//! - Real `vscode-api` examples are located from live facts at runtime; the
//!   well-known `authentication.getAccounts` row is checked when present.
//!
//! ## Limits
//!
//! - Metadata and generated samples only; no handler is executed.

use std::collections::BTreeSet;

use Reactor::{
	Codec::Shape,
	Schema::{Mechanism, ReturnKind},
};

use serde_json::json;

use crate::IPC::{ReactorCodecs::Codecs, ReactorSchema::Canonical::Canonical};

use super::Support;

#[test]
fn Canonical_Codecs_Cover_Every_Signed_Descriptor() {

	let Schema = Canonical::Current();

	let Expected = Schema.summary();

	let Codecs = Codecs::From_Schema(Schema);

	assert_eq!(Codecs.len(), Expected.with_signature);

	assert_eq!(Codecs.summary().codecs, Expected.with_signature);

	assert_eq!(Codecs.iter().count(), Codecs.len());

	let Ids:Vec<&str> =
		Codecs.iter().map(|Method| Method.id.as_str()).collect();

	let mut Sorted = Ids.clone();

	Sorted.sort_unstable();

	Sorted.dedup();

	assert_eq!(Ids, Sorted);

	for Window in Ids.windows(2) {
		assert!(
			Window[0] < Window[1],

			"ids not strictly ascending: {Window:?}"
		);
	}

	for Method in Codecs.iter() {
		let Descriptor = Schema.find(&Method.id).unwrap_or_else(|| {
			panic!("codec without canonical descriptor: {}", Method.id)
		});

		let Signature = Descriptor.signature.as_ref().unwrap_or_else(|| {
			panic!("codec descriptor without signature: {}", Method.id)
		});

		assert_eq!(
			Method.params.len(),

			Signature.params.len(),

			"{}",

			Method.id
		);

		for (Param, Declared) in
			Method.params.iter().zip(Signature.params.iter())

		{
			assert_eq!(Param.name, Declared.name, "{}", Method.id);

			assert_eq!(Param.optional, Declared.optional, "{}", Method.id);

			assert_eq!(Param.rest, Declared.rest, "{}", Method.id);

			// A well-formed, deterministic shape: describing and re-parsing
			// yields the same shape.
			assert_eq!(
				Shape::Parse(&Param.shape.Describe()),

				Param.shape,

				"param {} of {}",

				Param.name,

				Method.id
			);
		}

		assert_eq!(
			Method.returns,

			Shape::Parse(&Signature.returns),

			"{}",

			Method.id
		);

		assert_eq!(Method.return_kind, Signature.return_kind, "{}", Method.id);

		assert_eq!(
			Shape::Parse(&Method.returns.Describe()),

			Method.returns,

			"return of {}",

			Method.id
		);

		assert_eq!(Codecs.find(&Method.id), Some(Method));

		assert!(Codecs.find(&format!("{}.missing", Method.id)).is_none());
	}

	// Every canonical descriptor with a signature is represented, including
	// synthesized command descriptors when `ReactorCommands` is enabled.
	let Signed_Ids:BTreeSet<&str> = Schema
		.iter()
		.filter(|Descriptor| Descriptor.signature.is_some())
		.map(|Descriptor| Descriptor.id.as_str())
		.collect();

	let Codec_Ids:BTreeSet<&str> =
		Codecs.iter().map(|Method| Method.id.as_str()).collect();

	assert_eq!(Signed_Ids, Codec_Ids);

	// `Current` is one shared instance equal to a fresh build.
	assert!(std::ptr::eq(Codecs::Current(), Codecs::Current()));

	assert_eq!(Codecs::Current(), &Codecs::Build());

	assert_eq!(Codecs::Build(), Codecs);
}

#[test]
fn Summary_Matches_Recomputation_And_Is_Sorted() {

	let Schema = Canonical::Current();

	let Codecs = Codecs::From_Schema(Schema);

	let Summary = Codecs.summary();

	let mut Params = 0usize;

	let mut Unknown = 0usize;

	let mut Named = 0usize;

	for Method in Codecs.iter() {
		Unknown += Method.returns.Unknown_Count();

		Named += Method.returns.Named_Ref_Count();

		for Param in &Method.params {
			Params += 1;

			Unknown += Param.shape.Unknown_Count();

			Named += Param.shape.Named_Ref_Count();
		}
	}

	assert_eq!(Summary.codecs, Codecs.len());

	assert_eq!(Summary.params, Params);

	assert_eq!(Summary.returns, Codecs.len());

	assert_eq!(Summary.unknown_shapes, Unknown);

	assert_eq!(Summary.named_refs, Named);

	assert_eq!(
		Summary.descriptor_codecs,

		crate::IPC::ReactorCodecs::DescriptorCodec::All().len()
	);

	assert_eq!(Summary, Codecs::Build().summary());

	let Lines = Summary.lines();

	assert_eq!(Lines, Codecs::Build().summary().lines());

	let mut Sorted = Lines.clone();

	Sorted.sort();

	assert_eq!(Lines, Sorted);

	assert_eq!(
		Lines,

		vec![
			format!("codecs={}", Summary.codecs),

			format!("descriptor_codecs={}", Summary.descriptor_codecs),

			format!("named_refs={}", Summary.named_refs),

			format!("params={}", Summary.params),

			format!("returns={}", Summary.returns),

			format!("unknown_shapes={}", Summary.unknown_shapes),
		]
	);

	assert!(
		Lines.iter().any(|Line| Line == &format!("codecs={}", Codecs.len()))
	);
}

#[test]
fn Every_Canonical_Method_Validates_Generated_Values_Without_Panicking() {

	let Schema = Canonical::Current();

	let Codecs = Codecs::From_Schema(Schema);

	let mut Checked_Args = 0usize;

	let mut Checked_Named = 0usize;

	let mut Checked_Returns = 0usize;

	for Method in Codecs.iter() {
		// Malformed, empty and null calls never panic.
		let _ = Method.Validate_Args(&[]);

		let Nulls = vec![serde_json::Value::Null; Method.params.len()];

		let _ = Method.Validate_Args(&Nulls);

		let _ = Method.Validate_Named_Args(&serde_json::Map::new());

		let _ = Method.Validate_Result(&serde_json::Value::Null);

		// Arity: the empty call succeeds exactly when nothing is required.
		let Min = Method
			.params
			.iter()
			.filter(|Param| !Param.optional && !Param.rest)
			.count();

		assert_eq!(Method.Min_Args(), Min, "{}", Method.id);

		assert_eq!(
			Method.Validate_Args(&[]).is_ok(),

			Min == 0,

			"{}",

			Method.id
		);

		assert_eq!(
			Method.Max_Args(),

			if Method.params.iter().any(|Param| Param.rest) {
				None
			} else {
				Some(Method.params.len())
			},

			"{}",

			Method.id
		);

		if let Some(Args) = Support::Valid_Args(Method) {
			if let Err(Error) = Method.Validate_Args(&Args) {
				panic!(
					"generated valid args failed for {}: {} (args: {:?})",

					Method.id, Error, Args
				);
			}

			Checked_Args += 1;
		}

		if let Some(Named) = Support::Valid_Named_Args(Method) {
			if let Err(Error) = Method.Validate_Named_Args(&Named) {
				panic!(
					"generated valid named args failed for {}: {}",

					Method.id, Error
				);
			}

			Checked_Named += 1;
		}

		if let Some(Sample) = Support::Sample(&Method.returns) {
			if let Err(Error) = Method.Validate_Result(&Sample) {
				panic!(
					"generated valid return sample failed for {}: {} (sample: {:?})",

					Method.id, Error, Sample
				);
			}

			Checked_Returns += 1;
		}
	}

	assert!(Checked_Args > 0);

	assert!(Checked_Named > 0);

	assert!(Checked_Returns > 0);
}

#[test]
fn Vscode_Api_Examples_Found_At_Runtime() {

	let Schema = Canonical::Current();

	let Codecs = Codecs::From_Schema(Schema);

	// Locate a real vscode-api descriptor with exactly one required string
	// parameter at runtime; the test adapts if the embedded facts drift.
	let mut Example:Option<(String, String)> = None;

	for Descriptor in Schema.iter() {
		if Descriptor.mechanism != Mechanism::VscodeApi {
			continue;
		}

		let Some(Signature) = Descriptor.signature.as_ref() else {
			continue;
		};

		if Signature.params.len() != 1 {
			continue;
		}

		let Param = &Signature.params[0];

		if Param.optional || Param.rest || Param.ty != "string" {
			continue;
		}

		if Codecs.find(&Descriptor.id).is_some() {
			Example = Some((Descriptor.id.clone(), Param.name.clone()));

			break;
		}
	}

	let (Id, Param_Name) = Example
		.expect("a signed vscode-api row with one required string parameter");

	let Method = Codecs.find(&Id).expect("codec for the example row");

	assert_eq!(Method.params.len(), 1);

	let Param = &Method.params[0];

	assert_eq!(Param.name, Param_Name);

	assert_eq!(Param.shape, Shape::String);

	assert!(!Param.optional);

	assert!(!Param.rest);

	assert_eq!(Method.Min_Args(), 1);

	assert_eq!(Method.Max_Args(), Some(1));

	// Correct argument validates; wrong type, missing and extra arguments
	// produce structured errors at the argument paths.
	assert!(Method.Validate_Args(&[json!("value")]).is_ok());

	let Error = Method.Validate_Args(&[json!(42)]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string(), "[0]".to_string()]);

	assert_eq!(Error.expected, "string");

	assert_eq!(Error.actual, "42");

	let Error = Method.Validate_Args(&[]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string()]);

	assert_eq!(Error.expected, "at least 1 argument");

	assert_eq!(Error.actual, "0 arguments");

	assert!(Error.message.contains(&Param_Name), "message: {}", Error.message);

	let Error =
		Method.Validate_Args(&[json!("value"), json!("extra")]).unwrap_err();

	assert_eq!(Error.path, vec!["args".to_string()]);

	assert_eq!(Error.expected, "at most 1 argument");

	assert_eq!(Error.actual, "2 arguments");

	assert!(
		Method
			.Validate_Named_Args(&Support::Named_Args(&[(
				Param_Name.as_str(),

				json!("value")
			)]))
			.is_ok()
	);

	let Error = Method
		.Validate_Named_Args(&Support::Named_Args(&[(
			Param_Name.as_str(),

			json!(1),
		)]))
		.unwrap_err();

	assert_eq!(Error.path, vec![Param_Name.clone()]);

	assert_eq!(Error.expected, "string");

	let Error =
		Method.Validate_Named_Args(&Support::Named_Args(&[])).unwrap_err();

	assert_eq!(Error.path, vec![Param_Name.clone()]);

	assert_eq!(Error.actual, "missing");

	// A well-known row, checked only when the live facts still declare it.
	if let Some(Method) = Codecs.find("authentication.getAccounts") {
		assert_eq!(Method.params.len(), 1);

		assert_eq!(Method.params[0].name, "providerId");

		assert_eq!(Method.params[0].shape, Shape::String);

		assert!(!Method.params[0].optional);

		assert!(!Method.params[0].rest);

		assert!(Method.Validate_Args(&[json!("github")]).is_ok());

		assert!(Method.Validate_Args(&[json!(7)]).is_err());

		assert!(Method.Validate_Args(&[]).is_err());

		assert!(
			Method
				.Validate_Named_Args(&Support::Named_Args(&[(
					"providerId",

					json!("github")
				)]))
				.is_ok()
		);

		assert_eq!(Method.return_kind, ReturnKind::Thenable);

		assert_eq!(
			Method.returns,

			Shape::Thenable(Box::new(Shape::Array(Box::new(
				Shape::UnknownNamed(
					"AuthenticationSessionAccountInformation".to_string()
				)
			))))
		);

		// Thenable returns are metadata-only and accept any JSON value.
		assert!(Method.Validate_Result(&json!([])).is_ok());

		assert!(Method.Validate_Result(&json!("anything")).is_ok());
	}

	// Locate a real scalar-returning method at runtime and check its result
	// validation.
	let Scalar = Codecs.iter().find(|Method| {
		matches!(
			&Method.returns,

			Shape::Number | Shape::String | Shape::Boolean
		)
	});

	if let Some(Method) = Scalar {
		match &Method.returns {
			Shape::Number => {
				assert!(Method.Validate_Result(&json!(1)).is_ok());

				let Error = Method.Validate_Result(&json!("one")).unwrap_err();

				assert_eq!(Error.path, Vec::<String>::new());

				assert_eq!(Error.expected, "number");

				assert_eq!(Error.actual, "\"one\"");
			},

			Shape::String => {
				assert!(Method.Validate_Result(&json!("one")).is_ok());

				let Error = Method.Validate_Result(&json!(1)).unwrap_err();

				assert_eq!(Error.path, Vec::<String>::new());

				assert_eq!(Error.expected, "string");

				assert_eq!(Error.actual, "1");
			},

			Shape::Boolean => {
				assert!(Method.Validate_Result(&json!(true)).is_ok());

				let Error = Method.Validate_Result(&json!(1)).unwrap_err();

				assert_eq!(Error.path, Vec::<String>::new());

				assert_eq!(Error.expected, "boolean");
			},

			_ => {},
		}
	}

	// Locate a real array-returning method with a structural element shape and
	// check element validation.
	let Array_Return = Codecs.iter().find(|Method| {
		matches!(
			&Method.returns,

			Shape::Array(Element)
				if !matches!(
					Element.as_ref(),

					Shape::UnknownNamed(_) | Shape::Any | Shape::Unknown
				)
		)
	});

	if let Some(Method) = Array_Return {
		assert!(Method.Validate_Result(&json!([])).is_ok());

		let Error = Method.Validate_Result(&json!({})).unwrap_err();

		assert_eq!(Error.path, Vec::<String>::new());

		assert!(Error.expected.ends_with("[]"), "expected: {}", Error.expected);
	}
}
