//! Tests for `Mountain::Assembly` (the Mountain Element's `Materia::Assembly`
//! declaration).
//!
//! `Assembly::Graph` must fold and validate, and the declaration must pass
//! `Check` with every material carrying an address.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables
)]

use Mountain::Assembly;

#[test]
fn Assembly_Graph_Validates() {
	let Graph =
		Assembly::Graph().expect("the Mountain graph folds and validates");

	assert!(!Graph.Nodes.is_empty());

	assert!(Graph.Validate().is_ok());

	assert!(!Assembly::Materials().is_empty());

	assert!(!Assembly::Addresses().is_empty());

	Assembly::Declaration()
		.Check()
		.expect("the Mountain declaration passes Check");

	let Declaration = Assembly::Declaration();

	let Root = Backplane::Node::Assembly("Mountain".to_string());

	let Closed = Graph.Closure(&Root);

	for Each in &Declaration.Materials {
		assert!(
			Closed
				.iter()
				.any(|One| One == &Backplane::Node::Material(Each.clone())),
			"material `{Each}` is in the closure"
		);
	}

	for Each in &Declaration.Provides {
		assert!(
			Closed
				.iter()
				.any(|One| One == &Backplane::Node::Provider(Each.clone())),
			"provider `{Each}` is in the closure"
		);
	}
}
