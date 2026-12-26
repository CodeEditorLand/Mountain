//! # LibraryMountain::IPC::ReactorSchema::Test::VscodeApiCoverage: every vscode-api row is a typed descriptor
//!
//! ## Contract
//!
//! - Every row of the embedded `vscode-api.json` is found under its `Key` with
//!   the expected plane, mechanism, namespace, name, parsed signature,
//!   contract, provider, source and no capability/fallback.
//! - Summary signature and thenable counts agree with the facts (plus
//!   synthesized file and domain descriptor signatures when their features are
//!   enabled).
//!
//! ## Limits
//!
//! - Metadata assertions only.

use Reactor::{
	Routing::Contract,
	Schema::{Mechanism, Plane, ReturnKind, Signature},
};

use super::{
	super::{Canonical::Canonical, Facts},
	Support,
};

#[test]
fn Fn() {
	let Current = Canonical::Current();

	let Rows = Support::Api_Rows();

	assert!(!Rows.is_empty());

	let mut Signatures = 0usize;

	for Row in &Rows {
		let Key = Facts::Text(Row, "Key");

		assert!(!Key.is_empty());

		let Descriptor = Current
			.find(&Key)
			.unwrap_or_else(|| panic!("missing vscode-api row {Key}"));

		assert_eq!(Descriptor.id, Key);

		assert_eq!(
			Descriptor.plane,
			Plane::From_Label(&Facts::Text(Row, "Plane"))
		);

		assert_eq!(Descriptor.plane, Plane::RendererExtHost);

		assert_eq!(
			Descriptor.mechanism,
			Mechanism::From_Label(&Facts::Text(Row, "Mechanism"))
		);

		assert_eq!(Descriptor.mechanism, Mechanism::VscodeApi);

		let Namespace = Key.split('.').next().unwrap_or(&Key).to_string();

		let Name = Support::Api_Name(&Key).to_string();

		assert_eq!(Descriptor.namespace, Namespace);

		assert_eq!(Descriptor.name, Name);

		let Raw = Facts::Text(Row, "Signature");

		let Parsed = Signature::Parse(&Raw);

		let Signature = Descriptor
			.signature
			.as_ref()
			.unwrap_or_else(|| panic!("no signature for {Key}"));

		assert_eq!(Signature, &Parsed);

		assert_eq!(Signature.raw, Raw);

		if !Raw.is_empty() {
			Signatures += 1;
		}

		let Expected_Contract = if Parsed.return_kind == ReturnKind::Event
			|| Name.starts_with("onDid")
		{
			Contract::Event()
		} else {
			Contract::Request().cancellable(true)
		};

		assert_eq!(Descriptor.contract, Expected_Contract);

		assert_eq!(Descriptor.provider, Facts::Text(Row, "Provider"));

		assert_eq!(Descriptor.source, Facts::Text(Row, "Source"));

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());
	}

	// Every API row carries a non-empty signature.
	assert_eq!(
		Signatures,
		Rows.iter()
			.filter(|Row| !Facts::Text(Row, "Signature").is_empty())
			.count()
	);

	assert_eq!(Signatures, Rows.len());

	let Summary = Current.summary();

	let Expected_Thenables = Rows
		.iter()
		.filter(|Row| {
			Signature::Parse(&Facts::Text(Row, "Signature")).return_kind
				== ReturnKind::Thenable
		})
		.count();

	assert_eq!(Summary.thenables, Expected_Thenables);

	#[allow(unused_mut)]
	let mut Synthesized = 0usize;

	#[cfg(feature = "ReactorCommands")]
	{
		Synthesized += crate::IPC::ReactorCommands::Descriptor::All::Fn()
			.iter()
			.filter(|Command| {
				!Support::Earlier_Than_Descriptors().contains(Command.wire)
			})
			.count();
	}

	#[cfg(feature = "ReactorDomainCommands")]
	{
		Synthesized += crate::IPC::ReactorDomainCommands::Descriptor::All::Fn()
			.iter()
			.filter(|Command| {
				!Support::Earlier_Than_Domain().contains(Command.wire)
			})
			.count();
	}

	assert_eq!(Summary.with_signature, Signatures + Synthesized);

	assert_eq!(
		Summary.without_signature,
		Summary.total - Summary.with_signature
	);
}
