//! # Track::Derive: the model, read from the dispatcher's own source
//!
//! ## What this is
//!
//! Walks the `Try!` sequence, reads each domain, compares its claims with its
//! handlers, and collects the disagreements that can be proven.
//!
//! ## Why it exists
//!
//! This is the one place that turns Mountain's dispatch source into a record a
//! generator and a test can both read. It owns no vocabulary of its own: the
//! order comes from the macros, the claims from `Matches`, the implemented set
//! from `CreateEffect`, and the decline convention from both the dispatch macro
//! and the module's own declaration.
//!
//! ## What it refuses
//!
//! - A disagreement between the two spellings of the decline convention.
//! - A finding from a partial claim: `Unclaimed` is empty when the predicate
//!   accepts a set nobody enumerated, because the comparison would be a guess.
//! - A registration its own predicate does not accept.

use std::path::Path;

use super::{
	Arms,
	Complete,
	Declines,
	Domain,
	Evaluate,
	Evaluation,
	Exact,
	Finding,
	Matches,
	Order,
	Read,
	Record,
	Table,
};

/// Derive the whole model from one Mountain root.
pub fn Fn(Root:&Path) -> Result<Record::Struct, Vec<String>> {
	let Dispatcher = Read::Fn(&Root.join(super::DISPATCHER))?;

	let Steps = Order::Fn(&Dispatcher)?;

	let mut Domain:Vec<Domain::Struct> = Vec::new();

	let mut Finding:Vec<Finding::Struct> = Vec::new();

	for (Index, Step) in Steps.iter().enumerate() {
		let Relative = format!("{}/{}.rs", super::DOMAIN_ROOT, Step.Name);

		let Module = Read::Fn(&Root.join(&Relative))?;

		let Declares = Declines::Fn(&Module);

		match (Step.Declining, Declares) {
			(true, false) => {
				return Err(vec![format!(
					"`{}` is dispatched with `TryDeclining!` but does not \
					 declare `DECLINING`",
					Step.Name
				)]);
			},

			(false, true) => {
				return Err(vec![format!(
					"`{}` declares `DECLINING` but is dispatched with `Try!`",
					Step.Name
				)]);
			},

			_ => {},
		}

		let Form = Matches::Fn(&Module)
			.map_err(|Each| vec![format!("{}: {Each}", Step.Name)])?;

		let Operation = Arms::Fn(&Module)
			.map_err(|Each| vec![format!("{}: {Each}", Step.Name)])?;

		let Partial = !Complete::Fn(&Form);

		let Unimplemented:Vec<String> = Exact::Fn(&Form)
			.into_iter()
			.filter(|Each| !Operation.iter().any(|One| One == Each))
			.collect();

		let Unclaimed:Vec<String> = match Partial {
			true => Vec::new(),

			false => {
				Operation
					.iter()
					.filter(|Each| {
						Evaluate::Fn(&Form, Each) != Evaluation::Enum::True
					})
					.cloned()
					.collect()
			},
		};

		for Each in &Unimplemented {
			Finding.push(Finding::Struct {
				Kind:"Unimplemented".to_string(),

				Domain:Step.Name.clone(),

				Subject:Each.clone(),

				Detail:format!(
					"`{0}::Matches` claims `{1}` but `{0}::CreateEffect` has \
					 no arm for it, so the dispatcher returns its \
					 matched-without-handler error",
					Step.Name, Each
				),
			});
		}

		for Each in &Unclaimed {
			Finding.push(Finding::Struct {
				Kind:"Unclaimed".to_string(),

				Domain:Step.Name.clone(),

				Subject:Each.clone(),

				Detail:format!(
					"`{0}::CreateEffect` implements `{1}` but no form of \
					 `{0}::Matches` accepts it, so the arm is unreachable",
					Step.Name, Each
				),
			});
		}

		Domain.push(Domain::Struct {
			Name:Step.Name.clone(),

			Order:Index as u32,

			Declining:Step.Declining,

			Predicate:Form,

			Operation,

			Partial,

			Unimplemented,

			Unclaimed,
		});
	}

	let Registration = Read::Fn(&Root.join(super::REGISTRATION))?;

	let Provider = Table::Fn(&Registration)
		.map_err(|Each| vec![format!("{}: {Each}", super::REGISTRATION)])?;

	let Form = Matches::Fn(&Registration)
		.map_err(|Each| vec![format!("{}: {Each}", super::REGISTRATION)])?;

	for Row in &Provider {
		match Evaluate::Fn(&Form, &Row.Wire) {
			Evaluation::Enum::True => {},

			Other => {
				return Err(vec![format!(
					"the registration predicate does not accept `{}` \
					 ({Other:?})",
					Row.Wire
				)]);
			},
		}
	}

	let Realization = crate::Protocol::Stat::Fn(Root)?;

	for Each in &Realization {
		match Each.Authority.as_str() {
			"Unchecked" => {
				Finding.push(Finding::Struct {
					Kind:"Unchecked".to_string(),

					Domain:"FileSystem.Stat".to_string(),

					Subject:Each.Name.clone(),

					Detail:format!(
						"`{}` stats a path without consulting `PathSecurity`; \
						 if a check applies, it is at transport admission and \
						 not in this atom",
						Each.Name
					),
				});
			},

			_ => {},
		}
	}

	Ok(Record::Struct {
		Domain,
		Provider,
		Finding,
		Realization,
		Delegate:crate::Protocol::Service::Fn(Root)?,
	})
}
