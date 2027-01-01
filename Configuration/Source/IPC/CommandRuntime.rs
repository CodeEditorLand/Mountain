//! # LibraryMountain::IPC::CommandRuntime: canonical descriptor-backed command runtime
//!
//! ## Contract
//!
//! - One owner for every descriptor-backed IPC command runtime, parameterised
//!   by descriptor slice (`Slice::File` for `ReactorCommands`, `Slice::Domain`
//!   for `ReactorDomainCommands`): typed commands (`Command`),
//!   descriptor-driven decode (`Decode`), capability/context plan (`Plan`),
//!   plan-gated dispatch (`Dispatch`), the bounded completion proactor
//!   (`Proactor`) and execution (`Runtime`).
//! - `Slice::Enum` selects the compiled descriptor slice; `Slice::Trait` is the
//!   typed slice parameter whose `Command` is the slice's typed command enum.
//!   `Decode::Fn::Fn::<S>`, `Dispatch::Try::Fn::<S>`,
//!   `Dispatch::TryWithPlan::Fn::<S>`, `Dispatch::TryWithContext::Fn::<S>`,
//!   `Plan::Available::Fn::<S>`, `Plan::Requirements::Fn::<S>` and
//!   `Plan::Current::Fn::<S>` are generic over the slice.
//! - `Command::File::Enum` holds the twelve file commands and
//!   `Command::Domain::Enum` the 158 non-file commands; `Command::Trait` is the
//!   shared command behaviour (`Wire_Of`, `Execute`) implemented next to the
//!   private slice execute functions in `Runtime::Execute`.
//! - `Runtime::Execute::Fn` routes a typed command to the private slice
//!   function (`File` / `Domain`); the per-command arms stay split only by
//!   slice inside the one owner.
//! - `ExecutionContext::Struct` carries the optional application runtime and
//!   Tauri handle shared by both slices; `Satisfies` checks a descriptor's
//!   `Context::CommandDescriptorContext` need. `Slice::Enum::Admits` keeps the
//!   file slice's detached fallback and the domain slice's strict context gate.
//! - `Proactor` is one bounded (256) completion proactor; every
//!   descriptor-backed command completes through it.
//! - `CommandDescriptor` stays the single descriptor metadata owner and
//!   `ReactorDescriptor` the shared descriptor vocabulary; this module consumes
//!   both.
//!
//! ## Limits
//!
//! - Cargo features decide what code is compiled: `Command::File` and the file
//!   slice exist only with `ReactorCommands`, `Command::Domain` and the domain
//!   slice only with `ReactorDomainCommands`. A slice whose feature is off has
//!   an empty descriptor table and no typed command variants.
//! - The plan registers every compiled descriptor row; there is no partial
//!   registration.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Command;

pub mod Decode;

pub mod Dispatch;

pub mod ExecutionContext;

pub mod Plan;

pub mod Proactor;

pub mod Runtime;

pub mod Slice;

#[cfg(test)]
mod Test;
