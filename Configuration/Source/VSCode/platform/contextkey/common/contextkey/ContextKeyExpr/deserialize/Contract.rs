//! # LibraryMountain::VSCode::platform::contextkey::common::contextkey::ContextKeyExpr::deserialize::Contract: when-clause expression types
//!
//! ## Contract
//!
//! - `WhenExpression::Enum`: parsed form of a when clause.
//! - `CompareOperator::ContractCompareOperator`: relational comparison
//!   operator.
//! - `CompareOperand::ContractCompareOperand`: numeric or textual comparison
//!   operand.
//! - `Token::ContractTokenEnum`: lexical token produced by
//!   `Parse::Tokenize::Fn`.

#[path = "Contract/CompareOperand.rs"]
pub mod CompareOperand;

#[path = "Contract/CompareOperator.rs"]
pub mod CompareOperator;

#[path = "Contract/Token.rs"]
pub mod Token;

#[path = "Contract/WhenExpression.rs"]
pub mod WhenExpression;
