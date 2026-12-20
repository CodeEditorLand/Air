//! # Air::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - `FORBIDDEN_TOKENS`: research/driver artifacts the product plane must never
//!   reference (`Keys.json`, `Keys.rs`, `Research/`, `Policy.json`,
//!   `Schema.json`, `Dictionary.json`, `Protocol.json`, `Shortcuts.json`).
//! - `FORBIDDEN_DEPS`: research/driver crates Air must never depend on
//!   (`Water`, `Schema`, `Policy`, `Extension`, `Harness`, `Oracle`, `Shock`,
//!   `Coverage`, `Parity`, `Reverse`, `Flow`, `Addon`, `Script`, `Compile`,
//!   `Keys`, `Research`, `Driver`).
//! - `Scan_Text(Text) -> Vec<(usize, &'static str)>`: line-numbered forbidden
//!   token hits in code lines; `//` comments are not facts.
//! - `Deps_Of(Manifest) -> Vec<String>`: forbidden dependency names declared
//!   under `[dependencies]`, `[build-dependencies]` or `[dev-dependencies]`.
//! - `Facades_Of(Text) -> Vec<(usize, String)>`: `pub use` facade lines found
//!   in product source.
//! - `Report(AirRoot) -> Result<Summary, String>`: scans `Configuration/Source`
//!   and `Configuration/Build.rs` for forbidden references, `Keys`/`Research`
//!   files, forbidden dependencies, local classification ledgers
//!   (`Configuration/Classification.json`, `Configuration/RouteState.json`),
//!   `pub use` facades, the silent-null scan (`Store::Discard::Scan_Source`),
//!   and requires `README.md` to declare the Product plane.
//! - `Summary::Passed`: no forbidden references, files, dependencies, local
//!   ledgers or facades, `Silent == 0` and `Plane_Declared`.
//! - `Check(AirRoot) -> Result<String, String>`: hard gate.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; only `//` comments are stripped.
//! - Air has no generated tree; the gate does not read Water ledgers.
//! - `Scan_Source` counts exact null-return forms only.

use std::path::{Path, PathBuf};

/// Research/driver artifacts the product plane must never reference.
pub const FORBIDDEN_TOKENS:[&str; 8] = [
	"Keys.json",

	"Keys.rs",

	"Research/",

	"Policy.json",

	"Schema.json",

	"Dictionary.json",

	"Protocol.json",

	"Shortcuts.json",
];

/// Research/driver crates the product build must never depend on.
pub const FORBIDDEN_DEPS:[&str; 17] = [
	"Water",

	"Schema",

	"Policy",

	"Extension",

	"Harness",

	"Oracle",

	"Shock",

	"Coverage",

	"Parity",

	"Reverse",

	"Flow",

	"Addon",

	"Script",

	"Compile",

	"Keys",

	"Research",

	"Driver",
];

/// Product-plane boundary report.
#[derive(Clone, Debug, Default)]
pub struct Summary {

	/// Product source files scanned.
	pub Files_Scanned:usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs:Vec<String>,

	/// `Keys`/`Research` files found under `Configuration` or `Source`.
	pub Research_Files:Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Research_Deps:Vec<String>,

	/// Local classification ledgers that must live in Water instead.
	pub Local_Ledgers:Vec<String>,

	/// `pub use` facade lines under `Configuration/Source` (must be none).
	pub Facades:Vec<String>,

	/// Silent-null scan count over `Configuration/Source`.
	pub Silent:usize,

	/// Whether `README.md` declares the Product plane.
	pub Plane_Declared:bool,
}

impl Summary {

	/// Whether every product-plane boundary condition holds.
	pub fn Passed(&self) -> bool {
		self.Forbidden_Refs.is_empty()

			&& self.Research_Files.is_empty()

			&& self.Research_Deps.is_empty()

			&& self.Local_Ledgers.is_empty()

			&& self.Facades.is_empty()

			&& self.Silent == 0
			&& self.Plane_Declared
	}

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"files {} scanned; forbidden refs {} files {} deps {}; local ledgers \
			 {} facades {}; silent {}; plane {}",
			self.Files_Scanned,

			self.Forbidden_Refs.len(),

			self.Research_Files.len(),

			self.Research_Deps.len(),

			self.Local_Ledgers.len(),

			self.Facades.len(),

			self.Silent,

			self.Plane_Declared,
		)
	}
}

/// Line-numbered hits of a forbidden token in code lines.
///
/// `//` comments are not facts and are skipped.
pub fn Scan_Text(Text:&str) -> Vec<(usize, &'static str)> {

	let mut Out = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("//") {
			continue;
		}

		let Code = match Line.find("//") {
			Some(At) => &Line[..At],

			None => Line,
		};

		for Token in FORBIDDEN_TOKENS {
			if Code.contains(Token) {
				Out.push((Index + 1, Token));
			}
		}
	}

	Out
}

/// Forbidden dependency names declared in a Cargo manifest.
pub fn Deps_Of(Manifest:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	let mut Section = String::new();

	for Line in Manifest.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
			Section = Trimmed.to_string();

			continue;
		}

		if Section != "[dependencies]"
			&& Section != "[build-dependencies]"
			&& Section != "[dev-dependencies]"
		{
			continue;
		}

		let Some(Name) = Trimmed.split('=').next() else {
			continue;
		};

		let Name = Name.trim();

		if FORBIDDEN_DEPS.contains(&Name) {
			Out.push(format!("{}:{}", Section, Name));
		}
	}

	Out
}

/// `pub use` facade lines found in product source, line-numbered.
pub fn Facades_Of(Text:&str) -> Vec<(usize, String)> {

	let mut Out:Vec<(usize, String)> = Vec::new();

	for (Index, Line) in Text.lines().enumerate() {
		let Trimmed = Line.trim_start();

		if Trimmed.starts_with("pub use ") {
			Out.push((Index + 1, Trimmed.to_string()));
		}
	}

	Out
}

/// Collects every `*.rs` under `Dir`, sorted.
fn Rust_Files(Dir:&Path, Out:&mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Rust_Files(&Path, Out);
		} else if Path.extension().and_then(|Item| Item.to_str()) == Some("rs")

		{
			Out.push(Path);
		}
	}
}

/// Collects files under `Dir` whose file name is one of `Names`.
fn Named_Files(Dir:&Path, Names:&[&str], Out:&mut Vec<String>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		if Path.is_dir() {
			Named_Files(&Path, Names, Out);

			continue;
		}

		let Name = Path
			.file_name()
			.and_then(|Item| Item.to_str())
			.unwrap_or("")
			.to_string();

		if Names.contains(&Name.as_str()) {
			Out.push(Path.display().to_string());
		}
	}
}

/// Builds the boundary report for `AirRoot`.
///
/// # Errors
///
/// Returns an error when `Cargo.toml` or `README.md` is unreadable or a source
/// file cannot be read or scanned.
pub fn Report(AirRoot:&Path) -> Result<Summary, String> {

	let Configuration = AirRoot.join("Configuration");

	let mut Summary = Summary::default();

	let mut Files:Vec<PathBuf> = Vec::new();

	Rust_Files(&Configuration.join("Source"), &mut Files);

	let Build = Configuration.join("Build.rs");

	if Build.is_file() {
		Files.push(Build);
	}

	Files.sort();

	let Own =
		std::fs::canonicalize(Configuration.join("Source").join("Boundary.rs"))
			.ok();

	for Path in Files.iter() {
		if std::fs::canonicalize(Path)
			.ok()
			.is_some_and(|Item| Some(&Item) == Own.as_ref())

		{
			continue;
		}

		let Text = std::fs::read_to_string(Path).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Files_Scanned += 1;

		for (Line, Token) in Scan_Text(&Text) {
			let Relative = Path
				.strip_prefix(AirRoot)
				.unwrap_or(Path)
				.display()
				.to_string();

			Summary
				.Forbidden_Refs
				.push(format!("{}:{}: {}", Relative, Line, Token));
		}

		if Path
			.strip_prefix(&Configuration)
			.ok()
			.and_then(|Rest| Rest.to_str())
			.is_some_and(|Rest| Rest.starts_with("Source"))

		{
			let Relative = Path
				.strip_prefix(AirRoot)
				.unwrap_or(Path)
				.display()
				.to_string();

			for (Line, Text) in Facades_Of(&Text) {
				Summary
					.Facades
					.push(format!("{}:{}: {}", Relative, Line, Text));
			}
		}

		let Scan = Store::Discard::Scan_Source(&Text).map_err(|Error| {
			format!("boundary: {}: {Error}", Path.display())
		})?;

		Summary.Silent += Scan.Silent;
	}

	let mut Research:Vec<String> = Vec::new();

	Named_Files(&Configuration, &["Keys.json", "Keys.rs"], &mut Research);

	Research.sort();

	Summary.Research_Files = Research;

	let Manifest = std::fs::read_to_string(AirRoot.join("Cargo.toml"))
		.map_err(|Error| format!("boundary: Cargo.toml: {Error}"))?;

	Summary.Research_Deps = Deps_Of(&Manifest);

	for Name in ["Classification.json", "RouteState.json"] {
		let Path = Configuration.join(Name);

		if Path.is_file() {
			Summary.Local_Ledgers.push(Name.to_string());
		}
	}

	let Readme = std::fs::read_to_string(AirRoot.join("README.md"))
		.map_err(|Error| format!("boundary: README.md: {Error}"))?;

	Summary.Plane_Declared = Readme.contains("Product plane");

	Ok(Summary)
}

/// Hard boundary gate: returns the exact counts when green, refuses otherwise.
///
/// # Errors
///
/// Returns the `Report` error or the refusal detail with every count.
pub fn Check(AirRoot:&Path) -> Result<String, String> {

	let Summary = Report(AirRoot)?;

	if Summary.Passed() {
		Ok(Summary.Detail())
	} else {
		Err(format!("air_boundary refused: {}", Summary.Detail()))
	}
}
