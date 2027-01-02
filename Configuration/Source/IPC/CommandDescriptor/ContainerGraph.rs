//! # LibraryMountain::IPC::CommandDescriptor::ContainerGraph: canonical Container rows, Links and TypeRegistry view over the authored command descriptors
//!
//! ## Contract
//!
//! - `Rows` MUST project every authored `FileRows::ROWS` and `DomainRows::ROWS`
//!   row into one `Notice<CommandDescriptorSubject>` Container row keyed
//!   `CommandDescriptor:<wire>`, with typed Body (wire, capability, target,
//!   result layout, context, contract, feature gate, arguments), Context slot
//!   (`Scope` = context label, `Profile` = feature gate), Origin
//!   (`Mountain.CommandDescriptor`) and typed Facets (`Metadata` = contract,
//!   `Session` = context, `Feature` = feature gate).
//! - `Links` MUST emit `Provides` (command -> `Capability:<capability>`),
//!   `Implements` (command -> `Handler:<target>`) and `Routes` (command ->
//!   `Channel:<wire>`) `Link<R>` rows resolving to the same identities.
//! - `ContainerGraph` MUST include every Container row and every link endpoint
//!   as `ContainerRef::Resolved` and validate acyclic containment and endpoint
//!   integrity; `TypeRegistry` MUST register the `CommandDescriptor`
//!   TypeDescriptor with typed fields, slots and Provides/Implements/Routes
//!   relations.
//!
//! ## Limits
//!
//! - Pure projection of the authored rows; no second hand table and no dispatch
//!   behaviour. The generated `CommandWire`/`HandlerRegistry` projections
//!   consume the same authored/derived rows.

/// Typed Body of one command descriptor Container row.
pub mod CommandBody {
	/// One command descriptor Container body.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Wire method string.
		pub Wire: String,

		/// Stable capability id.
		pub Capability: String,

		/// Existing handler or router target.
		pub Target: String,

		/// Human-readable result layout.
		pub Result_Layout: String,

		/// Runtime context label.
		pub Context: String,

		/// Observable routing contract label.
		pub Contract: String,

		/// Compiling feature gate label.
		pub Feature_Gate: String,

		/// Declared arguments in decode order.
		pub Args: Vec<String>,
	}
}

/// Container subject Kind of one command descriptor row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CommandDescriptorSubject;

impl Common::Notice::Kind for CommandDescriptorSubject {
	type Body = CommandBody::Struct;

	type Status = Common::Notice::NoticeStatus::Enum;

	type Authority = String;

	type Rule = Common::Notice::RuleFields;

	type Origin = Common::Notice::OriginFields;

	type Measure = Common::Notice::ContainerMeasure;

	type Context = Common::Notice::ContextFields;

	type Link = Common::Notice::LinkFields;

	type Ability = Common::Notice::AbilityFields;

	type View = Common::Notice::ViewFields;

	type Store = Common::Notice::StoreFields;

	type Layout = Common::Notice::LayoutFields;

	type Wire = Common::Notice::WireFields;

	type Shape = Common::Notice::ShapeFields;

	type Channel = Common::Notice::Channel;

	type Facets = Vec<Common::Notice::FacetRow::Struct>;

	const Name: &'static str = "CommandDescriptor";
}

/// One command descriptor Container row: `Notice<CommandDescriptorSubject>`.
pub type CommandDescriptorNotice =
	Common::Notice::Notice<CommandDescriptorSubject>;

/// The generator provenance stamped on every projected row.
pub const Provenance: &str = "Mountain.CommandDescriptor";

/// The Context label of one authored context.
pub fn Context_Label(
	Context: super::Context::CommandDescriptorContext,
) -> &'static str {
	match Context {
		super::Context::CommandDescriptorContext::Detached => "Detached",

		super::Context::CommandDescriptorContext::Runtime => "Runtime",

		super::Context::CommandDescriptorContext::ApplicationHandle => {
			"ApplicationHandle"
		},

		super::Context::CommandDescriptorContext::RuntimeAndHandle => {
			"RuntimeAndHandle"
		},
	}
}

/// The Contract label of one authored routing contract.
pub fn Contract_Label(Contract: &Reactor::Routing::Contract::Contract) -> String {
	format!(
		"kind={:?};ordered={};cancellable={};mutating={};idempotent={}",
		Contract.kind,
		Contract.ordered,
		Contract.cancellable,
		Contract.mutating,
		Contract.idempotent
	)
}

fn Arg_Text(Arg: &super::ArgSpec::ArgumentSpec) -> String {
	format!(
		"{}:{}",
		Arg.name,
		if Arg.required { "required" } else { "optional" }
	)
}

fn Row_Notice(
	Source: &super::Row::CommandDescriptorRow,

	Feature_Gate: &'static str,
) -> CommandDescriptorNotice {
	let Wire = Source.channel.AsStr().to_string();

	let NoticeID = format!("CommandDescriptor:{Wire}");

	let Context = Context_Label(Source.context);

	let Contract = Contract_Label(&Source.contract);

	let Body = CommandBody::Struct {
		Wire: Wire.clone(),

		Capability: Source.capability.to_string(),

		Target: Source.target.to_string(),

		Result_Layout: Source.result_layout.to_string(),

		Context: Context.to_string(),

		Contract: Contract.clone(),

		Feature_Gate: Feature_Gate.to_string(),

		Args: Source.args.iter().map(Arg_Text).collect(),
	};

	let Facets = vec![
		Common::Notice::FacetRow::Struct {
			ID: format!("{NoticeID}/Metadata"),

			Facet: Common::Notice::NoticeFacet::Enum::Metadata,

			Subject: NoticeID.clone(),

			Name: String::from("Contract"),

			Value: Contract,

			Source: String::from("CommandDescriptor"),

			Provenance: String::from(Provenance),

			Weight: 1,
		},
		Common::Notice::FacetRow::Struct {
			ID: format!("{NoticeID}/Session"),

			Facet: Common::Notice::NoticeFacet::Enum::Session,

			Subject: NoticeID.clone(),

			Name: String::from("Context"),

			Value: Context.to_string(),

			Source: String::from("CommandDescriptor"),

			Provenance: String::from(Provenance),

			Weight: 1,
		},
		Common::Notice::FacetRow::Struct {
			ID: format!("{NoticeID}/Feature"),

			Facet: Common::Notice::NoticeFacet::Enum::Feature,

			Subject: NoticeID.clone(),

			Name: String::from("FeatureGate"),

			Value: Feature_Gate.to_string(),

			Source: String::from("CommandDescriptor"),

			Provenance: String::from(Provenance),

			Weight: 1,
		},
	];

	CommandDescriptorNotice::From_Parts(
		NoticeID,
		Body,
		Common::Notice::NoticeStatus::Enum::Declared,
		String::from("CommandDescriptor"),
		Common::Notice::RuleFields::default(),
		Common::Notice::OriginFields {
			Generator: String::from(Provenance),

			Upstream_Version: String::from("command-descriptor/1"),

			Upstream_Digest: String::new(),

			Certificate: String::new(),

			Source: String::from(
				"Element/Mountain/Configuration/Source/IPC/CommandDescriptor",
			),
		},
		Common::Notice::ContainerMeasure::default(),
		Common::Notice::ContextFields {
			Session: String::new(),

			Window: String::new(),

			Profile: Feature_Gate.to_string(),

			Variant: String::new(),

			Scope: Context.to_string(),
		},
		Common::Notice::LinkFields::default(),
		Common::Notice::AbilityFields::default(),
		Common::Notice::ViewFields::default(),
		Common::Notice::StoreFields::default(),
		Common::Notice::LayoutFields::default(),
		Common::Notice::WireFields::default(),
		Common::Notice::ShapeFields::default(),
		Common::Notice::Channel::default(),
		Facets,
	)
}

/// Every authored command descriptor as one canonical Container row.
pub fn Rows() -> Vec<CommandDescriptorNotice> {
	let mut Out: Vec<CommandDescriptorNotice> = Vec::new();

	for Source in super::FileRows::ROWS {
		Out.push(Row_Notice(Source, "ReactorCommands"));
	}

	for Source in super::DomainRows::ROWS {
		Out.push(Row_Notice(Source, "ReactorDomainCommands"));
	}

	Out
}

/// Every `Provides` Link from a command row to its capability identity.
pub fn Provides_Links() -> Vec<Common::Notice::Link<Common::Notice::Provides>> {
	Rows()
		.iter()
		.map(|Row| {
			Common::Notice::Link::<Common::Notice::Provides>::New(
				Row.NoticeID.clone(),
				format!("Capability:{}", Row.Body.Capability),
				String::from("capability"),
			)
		})
		.collect()
}

/// Every `Implements` Link from a command row to its handler target identity.
pub fn Implements_Links()
-> Vec<Common::Notice::Link<Common::Notice::Implements>> {
	Rows()
		.iter()
		.map(|Row| {
			Common::Notice::Link::<Common::Notice::Implements>::New(
				Row.NoticeID.clone(),
				format!("Handler:{}", Row.Body.Target),
				String::from("target"),
			)
		})
		.collect()
}

/// Every `Routes` Link from a command row to its channel wire identity.
pub fn Routes_Links() -> Vec<Common::Notice::Link<Common::Notice::Routes>> {
	Rows()
		.iter()
		.map(|Row| {
			Common::Notice::Link::<Common::Notice::Routes>::New(
				Row.NoticeID.clone(),
				format!("Channel:{}", Row.Body.Wire),
				String::from("wire"),
			)
		})
		.collect()
}

/// The canonical Container graph over the authored command descriptors.
pub fn ContainerGraph() -> Common::Notice::ContainerGraph {
	let mut Containers: Vec<Common::Notice::ContainerRef> = Vec::new();

	let mut Links: Vec<Common::Notice::LinkRow> = Vec::new();

	let mut Seen: Vec<String> = Vec::new();

	let mut Push =
		|ID: String,

		 Tag: &str,

		 Seen: &mut Vec<String>,

		 Containers: &mut Vec<Common::Notice::ContainerRef>| {
			if Seen.contains(&ID) {
				return;
			}

			Seen.push(ID.clone());

			Containers.push(Common::Notice::ContainerRef::Resolved(
				ID,
				Tag.to_string(),
			));
		};

	for Row in Rows() {
		Push(
			Row.NoticeID.clone(),
			"CommandDescriptor",
			&mut Seen,
			&mut Containers,
		);

		let Capability = format!("Capability:{}", Row.Body.Capability);

		let Target = format!("Handler:{}", Row.Body.Target);

		let Channel = format!("Channel:{}", Row.Body.Wire);

		Push(Capability.clone(), "Capability", &mut Seen, &mut Containers);

		Push(Target.clone(), "Handler", &mut Seen, &mut Containers);

		Push(Channel.clone(), "Channel", &mut Seen, &mut Containers);

		Links.push(Common::Notice::LinkRow {
			From: Row.NoticeID.clone(),

			To: Capability,

			Relation: Common::Notice::RelationKind::Enum::Provides,

			Label: String::from("capability"),
		});

		Links.push(Common::Notice::LinkRow {
			From: Row.NoticeID.clone(),

			To: Target,

			Relation: Common::Notice::RelationKind::Enum::Implements,

			Label: String::from("target"),
		});

		Links.push(Common::Notice::LinkRow {
			From: Row.NoticeID.clone(),

			To: Channel,

			Relation: Common::Notice::RelationKind::Enum::Routes,

			Label: String::from("wire"),
		});
	}

	Common::Notice::ContainerGraph { Containers, Links }
}

/// The canonical TypeRegistry view over the CommandDescriptor kind and its
/// Links.
pub fn TypeRegistry() -> Common::Notice::TypeRegistry {
	let Type_ID = String::from("TypeDescriptor:CommandDescriptor");

	let Field = |Name: &str, Type: &str| {
		Common::Notice::TypeField {
			Name: Name.to_string(),

			Type: Type.to_string(),

			Role: Common::Notice::TypeRole::Enum::Subject,

			Required: true,

			Cardinality: 1,

			Facet: Common::Notice::NoticeFacet::Enum::Metadata,
		}
	};

	let Slot = |Slot: Common::Notice::Slot::Enum,

	            Type: &str,

	            Facet: Common::Notice::NoticeFacet::Enum| {
		Common::Notice::SlotDescriptor {
			Slot,

			Type: Type.to_string(),

			Required: true,

			Cardinality: 1,

			Facet,
		}
	};

	let Relation = |Target: &str,

	                Relation: Common::Notice::RelationKind::Enum,

	                Label: &str| {
		Common::Notice::TypeRelationRow::Struct {
			Source: Type_ID.clone(),

			Target: Target.to_string(),

			Relation,

			Label: Label.to_string(),

			Role: Common::Notice::TypeRole::Enum::Container,

			Cardinality: 0,

			Required: false,
		}
	};

	let mut Descriptor = Common::Notice::TypeDescriptor::New(
		Type_ID.clone(),
		String::from("CommandDescriptor"),
		Common::Notice::TypeFamily::Enum::Structure,
		Common::Notice::TypeCategory::Enum::Schema,
		Common::Notice::MetaType::Enum::Structure,
	)
	.With_Role(Common::Notice::TypeRole::Enum::Container)
	.With_Capability(Common::Notice::Capability::Enum::Contain)
	.With_Capability(Common::Notice::Capability::Enum::Reference)
	.With_Field(Field("Wire", "Text"))
	.With_Field(Field("Capability", "Text"))
	.With_Field(Field("Target", "Text"))
	.With_Field(Field("Result_Layout", "Text"))
	.With_Field(Field("Context", "Text"))
	.With_Field(Field("Contract", "Text"))
	.With_Field(Field("Feature_Gate", "Text"))
	.With_Field(Field("Args", "TextList"))
	.With_Slot(Slot(
		Common::Notice::Slot::Enum::Identity,
		"NoticeID",
		Common::Notice::NoticeFacet::Enum::Identity,
	))
	.With_Slot(Slot(
		Common::Notice::Slot::Enum::Body,
		"CommandBody",
		Common::Notice::NoticeFacet::Enum::Metadata,
	))
	.With_Slot(Slot(
		Common::Notice::Slot::Enum::Context,
		"ContextFields",
		Common::Notice::NoticeFacet::Enum::Session,
	))
	.With_Slot(Slot(
		Common::Notice::Slot::Enum::Facets,
		"Facets",
		Common::Notice::NoticeFacet::Enum::Facets,
	))
	.With_Relation(Relation(
		"TypeDescriptor:Capability",
		Common::Notice::RelationKind::Enum::Provides,
		"capability",
	))
	.With_Relation(Relation(
		"TypeDescriptor:Handler",
		Common::Notice::RelationKind::Enum::Implements,
		"target",
	))
	.With_Relation(Relation(
		"TypeDescriptor:Channel",
		Common::Notice::RelationKind::Enum::Routes,
		"wire",
	));

	Descriptor.Body.Module = String::from("Mountain.IPC.CommandDescriptor");

	Descriptor.Body.Source = String::from(
		"Element/Mountain/Configuration/Source/IPC/CommandDescriptor",
	);

	let mut Registry = Common::Notice::TypeRegistry::New();

	Registry.Register(Descriptor);

	Registry
}