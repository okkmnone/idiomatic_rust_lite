#![doc = include_str!("../README.md")]
#![cfg_attr(true, no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![forbid(rustdoc::missing_crate_level_docs)]
#![warn(rustdoc::missing_doc_code_examples)]
#![forbid(unused_imports)]
#![deny(clippy::join_absolute_paths)]
#![deny(clippy::missing_safety_doc)]
#![deny(clippy::pedantic)]
#![deny(clippy::undocumented_unsafe_blocks)]
#![deny(clippy::unwrap_used)]
#![warn(dead_code, unknown_lints, mismatched_lifetime_syntaxes)]
#![deny(missing_docs)]
#![deny(unsafe_code)]
#![warn(
    clippy::too_many_lines,
    clippy::missing_panics_doc,
    clippy::enum_glob_use,
    clippy::match_same_arms,
    clippy::module_name_repetitions,
    clippy::similar_names,
    clippy::derive_partial_eq_without_eq
)]
#![allow(clippy::cast_lossless)]
#![allow(clippy::cast_precision_loss)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::uninlined_format_args)]

pub mod closure;
pub mod conversion;
pub mod dependability;
pub mod error;
pub mod flexibility;
pub mod future_proofing;
pub mod iterator;
pub mod naming;
pub mod newtype;
pub mod option_result;
pub mod predictability;
pub mod smart_ptr;
pub mod string;
pub mod trait_pattern;
pub mod type_safety;
