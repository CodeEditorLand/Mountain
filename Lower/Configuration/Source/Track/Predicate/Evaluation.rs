//! # Track::Predicate::Evaluation: the three answers a predicate can give

//! ## Contract
//!
//! - `Type`: aliases `Hosted::Predicate::Evaluation::Enum` (`True`, `False`,
//!   `Unknown`).
//! - `MUST NOT` collapse `Unknown` into `False`: the type keeps them distinct.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Evaluate` produces the value and
//!   `Derive` compares it.

/// The answer an evaluation can give.
pub type PredicateEvaluation = Hosted::Predicate::Evaluation::PredicateEvaluationEnum;
