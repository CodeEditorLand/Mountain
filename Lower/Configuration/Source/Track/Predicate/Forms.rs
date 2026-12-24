//! # Track::Predicate::Forms: one expression as a recursive predicate
//!
//! ## Contract
//!
//! - `Fn::Fn(Expression) -> Predicate::Enum::Type`: reads one expression as a
//!   recursive predicate - `==` between the `MethodName` binding and a string
//!   literal becomes `Exact`, `starts_with`/`ends_with` on it become
//!   `Prefix`/`Suffix`, `&&` and `||` become `All` and `Any`, `!` becomes
//!   `Not`, a `match` whose literal arms return `true` becomes `Any` of them,
//!   and anything else becomes `Unsupported` with its source text.
//! - `With::Fn(Expression, Table) -> Predicate::Enum::Type`: the same reader
//!   with the generated effect-claim table. `EffectClaims::Claims("Domain")
//!   .contains(&MethodName)` becomes `Any` of that domain's exact claims, and
//!   `EffectClaims::Matches("Domain", MethodName)` becomes `Any` of its exact,
//!   prefix and suffix claims in table order.
//! - `MUST` keep an unreadable condition as `Unsupported`, which evaluates to
//!   `Unknown` (mechanism: `match`).
//! - `MUST` treat a `Gate` claim as `Unsupported` (it accepts every method and
//!   the grammar has no wildcard form), never as an exact name.
//! - Refuses a `match` arm with a guard, a wildcard arm other than `_ =>
//!   false`, and a literal arm whose body is not `true`, by making the whole
//!   match `Unsupported` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not evaluate a condition; `Evaluate` does.
//! - A comparison other than `==`, a method call other than `starts_with` or
//!   `ends_with` on `MethodName` (or `contains` on an `EffectClaims::Claims`
//!   receiver), and any other operator are `Unsupported`.
//! - `Fn` reads with an empty claim table, so a claims call without `With`
//!   accepts no method; only `Matches` supplies the real table.
//!
//! Implementation detail: `MatchForms`, `Body`, `IsMethod`, `Literal`,
//! `Render`, `ClaimForm`, `ClaimDomain`, `ClaimDomainCall`, `IsEffectClaims`
//! and `IsMethodArgument` are private and used by `Fn`/`With` alone.

pub mod Fn;

pub mod With;

pub mod Claim;

pub mod Syntax;
