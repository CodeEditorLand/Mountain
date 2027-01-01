//! # LibraryMountain::IPC::ReactorSchema: canonical typed schema plane
//!
//! ## Contract
//!
//! - `Canonical::Build()` compiles one `Reactor::Schema::Schema` from the
//!   canonical generated `SurfaceDescriptor` row projection, the embedded
//!   Rest signature facts and the compiled descriptor tables, in this
//!   precedence order (first descriptor per id wins; later duplicates are
//!   discarded without changing the kept row):
//!   1. Canonical `SurfaceDescriptor` family `VSCodeAPI` rows (Maintain
//!      `DeriveTransport`/`CodegenTransport` projection): `VSCodeDTSSurface`
//!      pairs from every top-level namespace, including ambient declarations
//!      without `export`, verified against typed `Store::Upstream::VSCodeAPI`
//!      keys so every typed key has a canonical row; id = `namespace.name`
//!      (overload index suffix removed), plane `RendererExtHost`, mechanism
//!      `VSCodeAPI`, no signature, contract `Event` when the name starts with
//!      `onDid`, otherwise the conservative unknown contract, source
//!      `vscode.d.ts`.
//!   2. Typed `vscode-api.json` signature rows (embedded Rest fact): enrichment
//!      of the canonical endpoints with id = `Key`, plane and mechanism from
//!      the row labels, namespace = text before the first `.`, name = text
//!      after the last `.`, signature = `Signature::Parse` of the row
//!      `Signature`, contract `Event` when the return kind is `Event` or the
//!      name starts with `onDid`, otherwise `Request` (cancellable), provider =
//!      `Provider`, source = `Source`, no capability or fallback; every typed
//!      key must resolve to an existing canonical row, otherwise compilation
//!      fails closed and no API-only routing descriptor is inserted.
//!   3. `EffectClaims::All()` (projected from the canonical SurfaceDescriptor Effect rows): id = `Method`; absent ids
//!      become plane `Unknown`, mechanism `EffectClaim`, namespace = `Domain`,
//!      name = `Method`, conservative unknown contract, source
//!      `effectClaims.json`.
//!   4. `Generated::RPC` (`Surface_Generated`): `METHODS`, `DISPATCH`,
//!      `HANDLERS` and `GAPS` rows keyed by `Surface`; plane from the row
//!      `Side` (`ExtHost` -> `ExtHostRPC`, `MainThread` -> `RendererMain`,
//!      otherwise `Unknown`; dispatch and gap rows derive the side from their
//!      `MainThread*`/`ExtHost*` shape prefix), mechanism `ExtHostRPC`,
//!      namespace = `Shape`, name = `Method` for method/dispatch rows and
//!      `Shape` for handler/gap rows, conservative unknown contract, source
//!      `Generated::RPC::<TABLE>`. Provider is the row side for `METHODS`, the
//!      handler `Provider` for `HANDLERS`, `MainThread` for `DISPATCH` and
//!      empty for `GAPS`.
//!   5. `CommandDescriptor::All::File::Fn()` (`ReactorCommands`): id =
//!      `wire`, plane `Wind`, mechanism `Descriptor`, namespace/name split at
//!      the first `:` (or last `.`), signature synthesized from the declared
//!      `ArgSpec` rows (parameter name verbatim, type = declared `ArgKind`
//!      label, optional = not required) and `result_layout` (return kind
//!      classified from that layout), contract `ReadOnlyRequest` when the wire
//!      verb starts with `read`, `stat`, `exists` or `realpath`, otherwise
//!      `Request`, capability/fallback from the descriptor, provider = handler
//!      `target`, source `CommandDescriptor::File`.
//!   6. `CommandDescriptor::All::Domain::Fn()`
//!      (`ReactorDomainCommands`): id = `wire`, plane `Wind`, mechanism
//!      `Descriptor`, namespace/name split at the first `:` (or last `.`), a
//!      signature synthesized from the declared `ArgSpec` rows (parameter name
//!      verbatim, type = declared `ArgKind` label, optional = not required) and
//!      `result_layout` (return kind classified from that layout), contract/
//!      capability/fallback copied verbatim from the descriptor, empty provider
//!      and source `CommandDescriptor::Domain`.
//!   7. Canonical `SurfaceDescriptor` family `Reverse` rows (always compiled):
//!      id = `<Shape>/<Member>` (`Reverse/<Key>/<Request|Notification>`),
//!      plane `ExtHostRPC`, mechanism `ExtHostRPC`, namespace = row `Request`,
//!      name = handler wire from the row `TypeSignature`, no signature,
//!      contract `Request` for `/Request` rows and `Notification` for
//!      `/Notification` rows (the conservative unknown contract otherwise),
//!      provider = row `Handle` when present, source
//!      `Generated_Transport_SurfaceDescriptor`.
//! - `Canonical::Current()` builds once per process behind `OnceLock`;
//!   `Canonical::summary()` and `Canonical::find(id)` delegate to it.
//! - `Canonical::Provenance()` returns the routing fact provenance compiled in
//!   the same pass: every `EffectClaim`, generated `RPC` and `Descriptors` row
//!   records its table flag, first owner, RPC side and descriptor
//!   capability/contract under its id, even when an earlier source owns the
//!   descriptor. `ReactorParity::Catalog` projects its entries from `Current()`
//!   plus `Provenance()`, so this plane is the single source of surface
//!   descriptors. Reverse transport rows record no provenance, so the catalog
//!   stays inbound-only and its counts are unchanged. Domain command descriptor
//!   rows record no provenance either: they describe native Wind handlers
//!   already reachable through the default dispatcher, not inbound generated
//!   surfaces, so `ReactorParity::Catalog` and its counts stay unchanged when
//!   `ReactorDomainCommands` is enabled.
//! - `MUST NOT` hand-maintain a method list: every descriptor comes from a
//!   canonical `SurfaceDescriptor` row projection, an embedded Rest signature
//!   fact, a generated table or a compiled descriptor. The projected sources
//!   share the single `Projection::From_SurfaceDescriptor` owner.
//!
//! ## Limits
//!
//! - Duplicate ids keep the first descriptor only; the canonical descriptor's
//!   own provenance text is not unioned. For example an effect claim whose
//!   method equals a `vscode.d.ts` id keeps the `VSCodeAPI` descriptor; the
//!   routing tables that named it are still recorded in `Provenance`.
//! - RPC facts compile only with `Surface_Generated`; file descriptors only
//!   with `ReactorCommands`; domain descriptors only with
//!   `ReactorDomainCommands`. Without them those sources contribute zero rows.
//! - Domain descriptor signatures are synthesized metadata, not verbatim
//!   TypeScript: they list the declared arguments in declaration order without
//!   encoding `ArgSource` positions and use the human-readable `result_layout`
//!   as return text. `ReactorCodecs::MethodCodec` therefore offers positional
//!   validation in declaration order and advisory return validation, while
//!   `ReactorCodecs::DescriptorCodec` remains authoritative for wire arguments
//!   and keeps results as `Any`.
//! - Reverse transport rows need no feature beyond `ReactorSchema`: the
//!   generated transport manifest is always compiled. Their manifest `Kind`
//!   (`ChannelCall`/`ChannelEvent`) is transport metadata; the schema contract
//!   follows the id suffix (`Request`/`Notification`).
//! - Malformed embedded JSON or table rows yield zero rows from that source
//!   rather than panicking; the `Test` children pin the live row counts.
//! - `ReactorCommands` descriptor signatures are synthesized metadata (typed
//!   argument names and kinds from generated `ArgSpec` rows), not verbatim
//!   `vscode.d.ts` text; domain descriptor signatures are synthesized the same
//!   way from `CommandDescriptor::Domain` rows.
//! - Declared metadata is not behavioural proof; see `Reactor::Schema` limits.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Canonical;

pub mod Merge;

pub mod Projection;

pub mod Provenance;

pub mod VSCodeAPI;

pub mod VSCodeDts;

pub mod EffectClaim;

pub mod Reverse;

#[cfg(feature = "Surface_Generated")]
pub mod RPC;

#[cfg(feature = "ReactorCommands")]
pub mod Descriptors;

#[cfg(feature = "ReactorDomainCommands")]
pub mod DomainDescriptors;

#[cfg(test)]
mod Test;
