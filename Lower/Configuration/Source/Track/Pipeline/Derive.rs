//! # Track::Pipeline::Derive: the model, read from the dispatcher's own source

//! ## Contract
//!
//! - `Fn(Root) -> Result<Record::ModelRecordRow, Vec<String>>`: reads the
//!   dispatcher, walks the `Try!`/`TryDeclining!` chain, reads each domain's
//!   `<Name>/Matches.rs` and `<Name>/CreateEffect.rs` (plus
//!   `<Name>/Declining.rs` when it exists), and returns the domains, findings,
//!   registration table, stat realisations, delegate surface and input list.
//! - `MUST` read the canonical `Store::Upstream::EffectClaim` rows from
//!   `Target/Knowledge.redb` once and pass them to `Matches`, because the
//!   domains' `Matches::Fn` predicates delegate to
//!   `EffectClaims::Claimed_Exact`/`Matches`; the store path is declared in
//!   `Input`.
//! - `MUST` read the generated language-feature surface table
//!   (`Configuration/Generated/Surface/ILanguageFeaturesService.rs`) for the
//!   provider rows and as the `LanguageFeatures` domain's operations, and
//!   `LanguageFeatures/Matches.rs` for the registration predicate; every file
//!   read is declared in `Input`.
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

/// Derive the whole model from one Mountain root.
pub fn Fn(Root: &Path) -> Result<Record::ModelRecordRow, Vec<String>> {
	let Dispatcher =
		Read::Fn(&Root.join(crate::Track::Path::Dispatcher::Const))?;

	let Steps = Order::Fn::Fn(&Dispatcher)?;

	let mut Input: Vec<String> =
		vec![crate::Track::Path::Dispatcher::Const.to_string()];

	// The domains' `Matches` predicates delegate to the canonical effect-claim
	// rows, so the derivation reads the same `Store::Upstream::EffectClaim`
	// rows the dispatcher will.
	let ClaimsTable = Store::Upstream::EffectClaim::Read(
		&Root.join(crate::Track::Path::Claims::Const),
	)
	.map_err(|Each| {
		vec![format!(
			"effect claim rows ({}): {Each}",
			crate::Track::Path::Claims::Const
		)]
	})?
	.into_iter()
	.fold(
		crate::Track::Declaration::Claims::Table::ClaimsTable::new(),
		|mut Acc, Row| {
			Acc.entry(Row.Domain).or_default().push((Row.Method, Row.Kind));

			Acc
		},
	);

	Input.push(crate::Track::Path::Claims::Const.to_string());

	// The registration leaf declares the provider rows and the operations of
	// the `LanguageFeatures` domain; its predicate lives in the matches leaf.
	let Registration =
		Read::Fn(&Root.join(crate::Track::Path::Registration::Const))?;

	Input.push(crate::Track::Path::Registration::Const.to_string());

	let RegistrationMatches =
		Read::Fn(&Root.join(crate::Track::Path::RegistrationMatches::Const))?;

	Input.push(crate::Track::Path::RegistrationMatches::Const.to_string());

	let mut Domain: Vec<Domain::ModelDomain> = Vec::new();

	let mut Finding: Vec<Finding::ModelFinding> = Vec::new();

	for (Index, Step) in Steps.iter().enumerate() {
		let MatchesRelative = format!(
			"{}/{}/Matches.rs",
			crate::Track::Path::DomainRoot::Const,
			Step.Name
		);

		let CreateEffectRelative = format!(
			"{}/{}/CreateEffect.rs",
			crate::Track::Path::DomainRoot::Const,
			Step.Name
		);

		let DecliningRelative = format!(
			"{}/{}/Declining.rs",
			crate::Track::Path::DomainRoot::Const,
			Step.Name
		);

		let MatchesSource = Read::Fn(&Root.join(&MatchesRelative))?;

		Input.push(MatchesRelative);

		let CreateEffectSource = Read::Fn(&Root.join(&CreateEffectRelative))?;

		Input.push(CreateEffectRelative);

		match (
			Step.Declining,
			match Root.join(&DecliningRelative).exists() {
				true => {
					let DecliningSource =
						Read::Fn(&Root.join(&DecliningRelative))?;

					Input.push(DecliningRelative);

					Declines::Fn(&DecliningSource)
				},

				false => false,
			},
		) {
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

		let Form = Matches::Fn(&MatchesSource, &ClaimsTable)
			.map_err(|Each| vec![format!("{}: {Each}", Step.Name)])?;

		let Operation = Arms::Fn(
			&CreateEffectSource,
			match Step.Name.as_str() == "LanguageFeatures" {
				true => Some(&Registration),

				false => None,
			},
		)
		.map_err(|Each| vec![format!("{}: {Each}", Step.Name)])?;

		let Extraction = Extraction::Fn(&Form);

		let Enumeration = Enumeration::Fn(&Form);

		let Unimplemented: Vec<String> = Exact::Fn::Fn(&Form)
			.into_iter()
			.filter(|Each| !Operation.iter().any(|One| One == Each))
			.collect();

		// Membership is decidable whenever the predicate was fully read, even
		// when its accepted set cannot be listed. A prefix still rejects a name
		// it does not cover, so a handler outside it is provably unreachable.
		let Unclaimed: Vec<String> = match Extraction {
			false => Vec::new(),

			true => {
				Operation
					.iter()
					.filter(|Each| {
						Evaluate::Fn(&Form, Each) != Evaluation::True
					})
					.cloned()
					.collect()
			},
		};

		for Each in &Unimplemented {
			Finding.push(Finding::ModelFinding {
				Detail: format!(
					"`{0}Matches` claims `{1}` but `{0}CreateEffect` has no \
					 arm for it, so the dispatcher returns its \
					 matched-without-handler error",
					Step.Name, Each
				),

				Domain: Step.Name.clone(),

				Kind: "Unimplemented".to_string(),

				Subject: Each.clone(),
			});
		}

		for Each in &Unclaimed {
			Finding.push(Finding::ModelFinding {
				Detail: format!(
					"`{0}CreateEffect` implements `{1}` but no form of \
					 `{0}Matches` accepts it, so the arm is unreachable",
					Step.Name, Each
				),

				Domain: Step.Name.clone(),

				Kind: "Unclaimed".to_string(),

				Subject: Each.clone(),
			});
		}

		Domain.push(Domain::ModelDomain {
			Declining: Step.Declining,

			Enumeration,

			Extraction,

			Name: Step.Name.clone(),

			Operation,

			Order: Index as u32,

			Predicate: Form,

			Unclaimed,

			Unimplemented,
		});
	}

	// Reachability is a property of the chain, not of a domain: an arm in a
	// later domain is dead when an earlier one claims the method and cannot
	// decline.
	for Each in Reachability::Fn::Fn(&Domain) {
		Finding.push(Finding::ModelFinding {
			Detail: match Each.State.as_str() {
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

			Domain: Each.Domain.clone(),

			Kind: Each.State.clone(),

			Subject: Each.Operation.clone(),
		});
	}

	let Provider = Table::Fn::Fn(&Registration).map_err(|Each| {
		vec![format!("{}: {Each}", crate::Track::Path::Registration::Const)]
	})?;

	let Form =
		Matches::Fn(&RegistrationMatches, &ClaimsTable).map_err(|Each| {
			vec![format!(
				"{}: {Each}",
				crate::Track::Path::RegistrationMatches::Const
			)]
		})?;

	for Row in &Provider {
		match Evaluate::Fn(&Form, &Row.Wire) {
			Evaluation::True => {},

			Other => {
				return Err(vec![format!(
					"the registration predicate does not accept `{}` \
					 ({Other:?})",
					Row.Wire
				)]);
			},
		}
	}

	let Realization = crate::Protocol::Delegation::Stat::Fn::Fn(Root)?;

	for Each in &Realization {
		match Each.Authority.as_str() {
			"NoLocalCheckObserved" => {
				Finding.push(Finding::ModelFinding {
					Detail: format!(
						"`{}` stats a path without consulting `PathSecurity`; \
						 if a check applies, it is at transport admission and \
						 not in this atom",
						Each.Name
					),

					Domain: "FileSystem.Stat".to_string(),

					Kind: "NoLocalCheckObserved".to_string(),

					Subject: Each.Name.clone(),
				});
			},

			_ => {},
		}
	}

	let Delegate = crate::Protocol::Delegation::Service::Fn::Fn(Root)?;

	for (_, Relative) in crate::Protocol::Delegation::Stat::Sources::Const {
		Input.push(Relative.to_string());
	}

	Input.push(crate::Protocol::Delegation::Service::Source::Const.to_string());

	Ok(Record::ModelRecordRow {
		Delegate,
		Domain,
		Finding,
		Input,
		Provider,
		Realization,
	})
}

use std::path::Path;

use crate::Track::{
	Declaration::{Arms, Declines, Table},
	Model::{Domain, Finding, Reachability, Record},
	Predicate::{
		Enumeration,
		Evaluate,
		Evaluation::PredicateEvaluation as Evaluation,
		Exact,
		Extraction,
		Matches,
	},
	Syntax::{Order, Read},
};
