//! # Air::Test::Assembly: Element assembly declaration test
//!
//! ## What this is
//!
//! Tests for `Air::Assembly` (the Air Element's `Composite::Assembly`
//! declaration) via `Connective::Element_Assembly_Test!`: `Assembly::Graph`
//! must fold and validate, and the declaration must pass `Check` with every
//! material carrying an address.
//!
//! ## What it refuses
//!
//! - A graph that fails to fold or a declaration with an unaddressed material:
//!   the macro-generated test fails.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

Connective::Element_Assembly_Test!(Air, "Air");
