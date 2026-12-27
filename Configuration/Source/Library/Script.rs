//! # LibraryMountain::Script: compiled-script include macro and JSON binding
//!
//! ## Contract
//!
//! - `Script!` includes one compiled script from `OUT_DIR/<Path>.js`; the
//!   build's `Scripts` phase compiles every `.ts`/`.cts` under
//!   `Configuration/Source` with OXC.
//! - `Bind(<Source>, <Values>) -> Result<String, String>` parses one compiled
//!   script with OXC, replaces every free identifier reference named in the
//!   JSON object `Values` with that value as a parsed JavaScript literal, and
//!   emits the compact script through `oxc_codegen`. A script that does not
//!   parse, a binding that is not an object, or a value that is not
//!   serialisable is an error; placeholders are never patched as raw text, so
//!   occurrences inside strings or comments are left untouched.
//!
//! ## Limits
//!
//! - Only `Expression::Identifier` references are bound; property names,
//!   declaration ids and labels are not. Binding is all-or-nothing per call:
//!   every provided value is serialised even when the script never references
//!   it.

/// Include one compiled script from `OUT_DIR/<Path>.js`.
macro_rules! Script {
	($Path:literal) => {
		include_str!(concat!(env!("OUT_DIR"), "/", $Path, ".js"))
	};
}

/// Bind JSON values into the placeholder identifiers of one compiled script.
pub fn Bind(Source:&str, Values:&serde_json::Value) -> Result<String, String> {
	let Some(Object) = Values.as_object() else {
		return Err(String::from("script bindings must be a JSON object"));
	};

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = oxc_parser::Parser::new(
		&Allocator,
		Source,
		oxc_span::SourceType::unambiguous(),
	)
	.parse();

	if !Parsed.diagnostics.is_empty() {
		let Messages:Vec<String> =
			Parsed.diagnostics.iter().map(|Each| Each.to_string()).collect();

		return Err(format!("script does not parse: {}", Messages.join("; ")));
	}

	let mut Program = Parsed.program;

	let Serialized:Vec<(String, String)> = Object
		.iter()
		.map(|(Name, Value)| {
			serde_json::to_string(Value)
				.map(|Text| (Name.clone(), Text))
				.map_err(|Error| {
					format!("value for `{Name}` is not serialisable: {Error}")
				})
		})
		.collect::<Result<_, _>>()?;

	let mut Binder =
		Binder { Allocator:&Allocator, Values:&Serialized, Error:None };

	Binder.visit_program(&mut Program);

	if let Some(Error) = Binder.Error {
		return Err(Error);
	}

	Ok(oxc_codegen::Codegen::new()
		.with_options(oxc_codegen::CodegenOptions::minify())
		.build(&Program)
		.code)
}

/// AST visitor that swaps placeholder identifier expressions for JSON literals.
struct Binder<'a> {
	Allocator:&'a oxc_allocator::Allocator,

	Values:&'a [(String, String)],

	Error:Option<String>,
}

use oxc_ast_visit::VisitMut;

impl<'a> oxc_ast_visit::VisitMut<'a> for Binder<'a> {
	fn visit_expression(&mut self, It:&mut oxc_ast::ast::Expression<'a>) {
		let Name = match &*It {
			oxc_ast::ast::Expression::Identifier(Identifier) => {
				Some(Identifier.name.as_str())
			},

			_ => None,
		};

		if let Some(Name) = Name {
			let Values = self.Values;

			let Json = Values
				.iter()
				.find(|(Key, _)| Key.as_str() == Name)
				.map(|(_, Json)| Json.as_str());

			if let Some(Json) = Json {
				let Allocator = self.Allocator;

				match oxc_parser::Parser::new(
					Allocator,
					Json,
					oxc_span::SourceType::mjs(),
				)
				.parse_expression()
				{
					Ok(Value) => {
						*It = Value;
					},

					Err(Error) => {
						self.Error = Some(format!(
							"value for `{Name}` is not a JavaScript expression: {Error}"
						));
					},
				}

				return;
			}
		}

		oxc_ast_visit::walk_mut::walk_expression(self, It);
	}
}
