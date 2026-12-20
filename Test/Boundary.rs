//! # Air::Test::Boundary: product-plane boundary gate tests
//!
//! ## Contract
//!
//! - `Scan_Text_Ignores_Comments_And_Names_Code_Hits`: proves `//` comments are
//!   not facts and code hits are line-numbered.
//! - `Deps_Of_Reports_Only_Forbidden_Product_Dependencies`: proves the manifest
//!   scan reports forbidden crates in the three dependency sections and ignores
//!   product crates.
//! - `Facades_Of_Reports_Pub_Use_Lines`: proves `pub use` lines are reported
//!   and `//` comments are not.
//! - `Current_Tree_Reports_Boundary_State`: proves the live Air tree has no
//!   forbidden references, research files, forbidden dependencies, local
//!   ledgers or facades, `Silent == 0`, `Plane_Declared`, and `Check` passes
//!   with the exact counts.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Air has no generated tree, so the gate does not read Water ledgers.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::Path;

use Air::Boundary::{self, Deps_Of, Facades_Of, Scan_Text};

#[test]
fn Scan_Text_Ignores_Comments_And_Names_Code_Hits() {
	let Text = "// Policy.json in a comment\nlet a = \"Schema.json\";\nlet b = load(\"Keys.json\");\nlet c = \"Protocol.json\";\n";

	assert_eq!(
		Scan_Text(Text),
		vec![
			(2, "Schema.json"),
			(3, "Keys.json"),
			(4, "Protocol.json"),
		]
	);
}

#[test]
fn Deps_Of_Reports_Only_Forbidden_Product_Dependencies() {
	let Manifest = "[package]\nname = \"Air\"\n\n[dependencies]\nCommon = { workspace = true }\nWater = { workspace = true }\n\n[build-dependencies]\nConnective = { workspace = true }\n\n[dev-dependencies]\nSchema = { workspace = true }\n";

	assert_eq!(
		Deps_Of(Manifest),
		vec![
			"[dependencies]:Water".to_string(),
			"[dev-dependencies]:Schema".to_string(),
		]
	);
}

#[test]
fn Facades_Of_Reports_Pub_Use_Lines() {
	let Text = "pub use crate::X;\n\tpub use Other::Y as Z;\nuse crate::Q;\n// pub use in comment\n";

	let Hits = Facades_Of(Text);

	assert_eq!(Hits.len(), 2, "{Hits:?}");

	assert_eq!(Hits[0].0, 1);

	assert_eq!(Hits[1].0, 2);
}

#[test]
fn Current_Tree_Reports_Boundary_State() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Summary = Boundary::Report(Root).expect("report");

	assert!(Summary.Files_Scanned > 10, "{}", Summary.Detail());

	assert!(Summary.Forbidden_Refs.is_empty(), "{:?}", Summary.Forbidden_Refs);

	assert!(Summary.Research_Files.is_empty(), "{:?}", Summary.Research_Files);

	assert!(Summary.Research_Deps.is_empty(), "{:?}", Summary.Research_Deps);

	assert!(Summary.Local_Ledgers.is_empty(), "{:?}", Summary.Local_Ledgers);

	assert!(Summary.Facades.is_empty(), "{:?}", Summary.Facades);

	assert_eq!(Summary.Silent, 0, "silent nulls");

	assert!(Summary.Plane_Declared, "README must declare the Product plane");

	assert!(Summary.Passed(), "{}", Summary.Detail());

	let Detail = Boundary::Check(Root).expect("boundary gate passes");

	assert!(Detail.contains("forbidden refs 0 files 0 deps 0"), "{Detail}");

	assert!(Detail.contains("facades 0"), "{Detail}");

	assert!(Detail.contains("silent 0"), "{Detail}");

	assert!(Detail.contains("plane true"), "{Detail}");
}