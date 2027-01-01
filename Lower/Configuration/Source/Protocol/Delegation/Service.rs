//! # Protocol::Delegation::Service: the Cocoon service delegation surface
//!
//! ## Contract
//!
//! - `Fn::Fn(Root) -> Result<Vec<Delegate::DelegationDelegate>, Vec<String>>`: reads
//!   `RPC/Cocoon/CocoonService/Method/ImplCocoonService.rs`, finds the `impl
//!   CocoonService` block, and returns one row per method with its request
//!   type, response type, delegation shape and written call.
//! - `Body::Shape::Fn` MUST be `Uniform` when the body is one `.await` call
//!   passing `self` first and `request.into_inner()` last, `Dispatcher` when it
//!   passes `request` whole, and `Special` otherwise (mechanism: `match`).
//! - `MUST` read the impl from parsed syntax, not from text.
//! - Refuses a method without a readable request or response type, a file with
//!   no `impl CocoonService`, and an impl with no method, by returning `Err`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not check that the called handler exists or accepts those types.
//! - `Request` unwraps at most one generic wrapper and `Response` at most two;
//!   any other nesting is not normalised.
//!
//! Implementation detail: `Impl`, `Request`, `Response`, `Argument`, `Deep`,
//! `Text`, `Name`, `Shape` and `Written` are private and used by `Fn` alone.

pub mod Source;

pub mod Trait;

pub mod Fn;

pub mod Impl;

pub mod Signature;

pub mod Body;

#[cfg(test)]
mod Test;
