//! # Track::Derive: the model, read from the dispatcher's own source
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Record::Struct, Vec<String>>`: reads the dispatcher,
//!   walks the `Try!`/`TryDeclining!` chain, reads each domain's `Matches` and
//!   `CreateEffect`, and returns the domains, findings, registration table,
//!   stat realisations, delegate surface and input list.
//! - `MUST` read `Generated/Rest/EffectClaims.rs` once and pass its rows to
//!   `Matches`, because the domains' `Matches` predicates delegate to
//!   `EffectClaims::Claims`/`Matches`; the table is declared in `Input`.
//! - Refuses a module dispatched with `TryDeclining!` that does not declare
//!   `DECLINING`, and one that declares it but is dispatched with `Try!`, by
//!   returning `Err` (mechanism: `match` on `(Step.Declining, Declares)`).
//! - Refuses a registration wire the registration predicate does not accept by
//!   returning `Err` (mechanism: `match` on `Evaluate::Fn`).
//! - `MUST` leave `Unclaimed` empty when the predicate was not fully read
//!   (`Extraction` false), so an empty list is never a proof (mechanism:
//!   `match`).
//! - `MUST` report `Unimplemented`, `Unclaimed`, `Shadowed`/`Unresolved` and
//!   `NoLocalCheckObserved` as findings; it never repairs them.
//!
//! ## Limits
//!
//! - Does not resolve reachability for a predicate that evaluates to `Unknown`;
//!   it reports `Unresolved`.
//! - Reports the disagreements it can prove from syntax; a claim it cannot read
//!   is not compared.

use std::path::Path;

use super::{
	Arms,
	Claims,
	Declines,
	Domain,
	Enumeration,
	Evaluate,
	Evaluation,
	Exact,
	Extraction,
	Finding,
	Matches,
	Order,
	Reachability,
	Read,
	Record,
	Table,
};

/// Derive the whole model from one Mountain root.
pub fn Fn(Root:&Path) -> Result<Record::Struct, Vec<String>> {
	let Dispatcher = Read::Fn(&Root.join(super::DISPATCHER))?;

	let Steps = Order::Fn(&Dispatcher)?;

	let mut Input:Vec<String> = vec![super::DISPATCHER.to_string()];

	// The domains' `Matches` predicates delegate to the generated effect-claim
	// table, so the derivation reads the same rows the dispatcher will.
	let ClaimsSource = Read::Fn(&Root.join(super::CLAIMS))?;

	let ClaimsTable = Claims::Fn(&ClaimsSource)
		.map_err(|Each| vec![format!("{}: {Each}", super::CLAIMS)])?;

	Input.push(super::CLAIMS.to_string());

	let mut Domain:Vec<Domain::Struct> = Vec::new();

	let mut Finding:Vec<Finding::Struct> = Vec::new();

	for (Index, Step) in Steps.iter().enumerate() {
		let Relative = format!("{}/{}.rs", super::DOMAIN_ROOT, Step.Name);

		let Module = Read::Fn(&Root.join(&Relative))?;

		Input.push(Relative.clone());

		match (Step.Declining, Declines::Fn(&Module)) {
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

		let Form = Matches::Fn(&Module, &ClaimsTable)
			.map_err(|Each| vec![format!("{}: {Each}", Step.Name)])?;

		let Operation = Arms::Fn(&Module)
			.map_err(|Each| vec![format!("{}: {Each}", Step.Name)])?;

		let Extraction = Extraction::Fn(&Form);

		let Enumeration = Enumeration::Fn(&Form);

		let Unimplemented:Vec<String> = Exact::Fn(&Form)
			.into_iter()
			.filter(|Each| !Operation.iter().any(|One| One == Each))
			.collect();

		// Membership is decidable whenever the predicate was fully read, even
		// when its accepted set cannot be listed. A prefix still rejects a name
		// it does not cover, so a handler outside it is provably unreachable.
		let Unclaimed:Vec<String> = match Extraction {
			false => Vec::new(),

			true => {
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
				Detail:format!(
					"`{0}Matches` claims `{1}` but `{0}CreateEffect` has no \
					 arm for it, so the dispatcher returns its \
					 matched-without-handler error",
					Step.Name, Each
				),

				Domain:Step.Name.clone(),

				Kind:"Unimplemented".to_string(),

				Subject:Each.clone(),
			});
		}

		for Each in &Unclaimed {
			Finding.push(Finding::Struct {
				Detail:format!(
					"`{0}CreateEffect` implements `{1}` but no form of \
					 `{0}Matches` accepts it, so the arm is unreachable",
					Step.Name, Each
				),

				Domain:Step.Name.clone(),

				Kind:"Unclaimed".to_string(),

				Subject:Each.clone(),
			});
		}

		Domain.push(Domain::Struct {
			Declining:Step.Declining,

			Enumeration,

			Extraction,

			Name:Step.Name.clone(),

			Operation,

			Order:Index as u32,

			Predicate:Form,

			Unclaimed,

			Unimplemented,
		});
	}

	// Reachability is a property of the chain, not of a domain: an arm in a
	// later domain is dead when an earlier one claims the method and cannot
	// decline.
	for Each in Reachability::Fn(&Domain) {
		Finding.push(Finding::Struct {
			Detail:match Each.State.as_str() {
				"Shadowed" => {
					format!(
						"`{}` implements `{}`, but `{}` claims it earlier and \
						 cannot decline, so the arm never runs",
						Each.Domain, Each.Operation, Each.By
					)
				},

				_ => {
					format!(
						"`{}` implements `{}`, and `{}` claims an unreadable \
						 set earlier without declining, so reachability is \
						 unresolved",
						Each.Domain, Each.Operation, Each.By
					)
				},
			},

			Domain:Each.Domain.clone(),

			Kind:Each.State.clone(),

			Subject:Each.Operation.clone(),
		});
	}

	let Registration = Read::Fn(&Root.join(super::REGISTRATION))?;

	let Provider = Table::Fn(&Registration)
		.map_err(|Each| vec![format!("{}: {Each}", super::REGISTRATION)])?;

	let Form = Matches::Fn(&Registration, &ClaimsTable)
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
			"NoLocalCheckObserved" => {
				Finding.push(Finding::Struct {
					Detail:format!(
						"`{}` stats a path without consulting `PathSecurity`; \
						 if a check applies, it is at transport admission and \
						 not in this atom",
						Each.Name
					),

					Domain:"FileSystem.Stat".to_string(),

					Kind:"NoLocalCheckObserved".to_string(),

					Subject:Each.Name.clone(),
				});
			},

			_ => {},
		}
	}

	let Delegate = crate::Protocol::Service::Fn(Root)?;

	Input.push(super::REGISTRATION.to_string());

	for (_, Relative) in crate::Protocol::Stat::SOURCES {
		Input.push(Relative.to_string());
	}

	Input.push(crate::Protocol::Service::SOURCE.to_string());

	Ok(Record::Struct {
		Delegate,
		Domain,
		Finding,
		Input,
		Provider,
		Realization,
	})
}
