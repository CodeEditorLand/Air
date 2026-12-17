//! # Air::Test::Assembly: Element assembly declaration test
//!
//! ## What this is
//!
//! Tests for `Air::Assembly` (the Air Element's `Materia::Assembly`
//! declaration) via `Backplane::Element_Assembly_Test!`: `Assembly::Graph` must
//! fold and validate, and the declaration must pass `Check` with every material
//! carrying an address.
//!
//! ## What it refuses
//!
//! - A graph that fails to fold or a declaration with an unaddressed material:
//!   the macro-generated test fails.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	clippy::single_match
)]

Backplane::Element_Assembly_Test!(AirLibrary, "Air");
