//! # LibraryAir::Indexing::Test: indexing unit tests
//!
//! ## Contract
//!
//! - Proves: `MatchesExclude` matches the file name and directory components
//!   below the scanned root and excludes nothing for an empty pattern list;
//!   `ScanDirectory` honours `exclude_patterns` (files and whole directory
//!   subtrees) and `max_depth` (with `0` keeping the default bound of 10).
//! - Proves: `CollectSymbols` matches symbol names case-insensitively and never
//!   returns more than `max_results` entries.
//! - Refuses: nothing at this level; assertions fail the test run.
//!
//! ## Limits
//!
//! - The scan tests use a `tempfile::TempDir` on the local filesystem and do
//!   not exercise `ignore` gitignore rules or unreadable files.

#[cfg(test)]
mod Test {
	/// Build an indexing config that accepts `.rs` files up to 10 MB.
	fn indexing_config() -> IndexingConfig {
		IndexingConfig {
			Enabled:true,

			MaxFileSizeMb:10,

			FileTypes:vec!["*.rs".to_string()],

			UpdateIntervalMinutes:30,

			IndexDirectory:String::new(),

			MaxParallelIndexing:4,
		}
	}

	/// Return the file names of `paths` as lossy strings.
	fn names_of(paths:&[std::path::PathBuf]) -> Vec<String> {
		paths
			.iter()
			.map(|each| {
				each.file_name()
					.map(|name| name.to_string_lossy().to_string())
					.unwrap_or_default()
			})
			.collect()
	}

	/// Assertion: `MatchesExclude` excludes nothing for an empty list, matches
	/// `*.ext` against the file name, matches an exact directory component
	/// below the root, and ignores components above the root.
	#[test]
	fn matches_exclude_checks_file_name_and_directory_components() {
		let root = std::path::Path::new("/work");

		assert!(!MatchesExclude(
			root,
			std::path::Path::new("/work/src/main.rs"),
			&[]
		));

		assert!(MatchesExclude(
			root,
			std::path::Path::new("/work/src/main.log"),
			&["*.log".to_string()]
		));

		assert!(MatchesExclude(
			root,
			std::path::Path::new("/work/node_modules/pkg/index.js"),
			&["node_modules".to_string()]
		));

		assert!(!MatchesExclude(
			root,
			std::path::Path::new("/work/src/main.rs"),
			&["target".to_string()]
		));

		assert!(MatchesExclude(
			root,
			std::path::Path::new("/work/target/debug/app"),
			&["target".to_string()]
		));
	}

	/// Assertion: `ScanDirectory` skips excluded files and directory subtrees
	/// and bounds recursion by `max_depth`; `max_depth` 0 keeps the default
	/// bound of 10.
	#[tokio::test]
	async fn scan_directory_honours_exclude_patterns_and_max_depth() {
		let dir = tempfile::tempdir().expect("create temp dir");

		let root = dir.path();

		std::fs::create_dir_all(root.join("src").join("deep")).unwrap();

		std::fs::create_dir_all(root.join("skipme")).unwrap();

		std::fs::write(root.join("top.rs"), "fn top() {}").unwrap();

		std::fs::write(root.join("notes.txt"), "notes").unwrap();

		std::fs::write(root.join("src").join("lib.rs"), "fn lib() {}").unwrap();

		std::fs::write(
			root.join("src").join("deep").join("deep.rs"),
			"fn deep() {}",
		)
		.unwrap();

		std::fs::write(
			root.join("skipme").join("ignored.rs"),
			"fn ignored() {}",
		)
		.unwrap();

		let config = indexing_config();

		let path = root.to_string_lossy().to_string();

		let (files, result) = ScanDirectory(
			&path,
			vec!["*.rs".to_string()],
			&config,
			2,
			vec!["skipme".to_string()],
			2,
		)
		.await
		.expect("scan depth 2");

		let names = names_of(&files);

		assert!(names.contains(&"top.rs".to_string()), "{names:?}");

		assert!(names.contains(&"lib.rs".to_string()), "{names:?}");

		assert!(!names.contains(&"deep.rs".to_string()), "{names:?}");

		assert!(!names.contains(&"ignored.rs".to_string()), "{names:?}");

		assert!(!names.contains(&"notes.txt".to_string()), "{names:?}");

		assert!(result.Validate().is_ok());

		assert!(!result.NoticeID.is_empty());

		assert_eq!(result.Body.files_found, 2);

		let (all, _) = ScanDirectory(
			&path,
			vec!["*.rs".to_string()],
			&config,
			2,
			vec!["skipme".to_string()],
			0,
		)
		.await
		.expect("scan default depth");

		let names = names_of(&all);

		assert!(names.contains(&"deep.rs".to_string()), "{names:?}");

		assert!(!names.contains(&"ignored.rs".to_string()), "{names:?}");

		assert_eq!(all.len(), 3);

		let (none, _) = ScanDirectory(
			&path,
			vec!["*.rs".to_string()],
			&config,
			2,
			vec!["*.rs".to_string()],
			0,
		)
		.await
		.expect("scan all excluded");

		assert!(none.is_empty(), "{:?}", names_of(&none));
	}

	/// Build a symbol location for `name` at line 1 of `/tmp/a.rs`.
	fn symbol_location(name:&str) -> SymbolLocation {
		let Row = SymbolLocationBody {
			file_path:std::path::PathBuf::from("/tmp/a.rs"),

			line:1,

			symbol:SymbolInfoBody {
				name:name.to_string(),

				kind:SymbolKind::Function,

				line:1,

				column:0,

				full_path:name.to_string(),
			}
			.Into_Row(),
		}
		.Into_Row();

		assert!(Row.Validate().is_ok());

		assert!(Row.NoticeID.contains(name));

		Row
	}

	/// Assertion: `CollectSymbols` matches names case-insensitively and never
	/// returns more than `max_results` symbols even when several symbol names
	/// match; `max_results` 0 returns nothing.
	#[test]
	fn collect_symbols_never_exceeds_max_results() {
		let mut symbol_index = bbtree::unsync::BBTreeMap::new();

		symbol_index
			.insert("alphaOne".to_string(), vec![symbol_location("alphaOne")]);

		symbol_index.insert(
			"alphaTwo".to_string(),
			vec![symbol_location("alphaTwo"), symbol_location("alphaTwo")],
		);

		symbol_index.insert("beta".to_string(), vec![symbol_location("beta")]);

		let index = FileIndexBody {
			files:bbtree::unsync::BBTreeMap::new(),

			content_index:bbtree::unsync::BBTreeMap::new(),

			symbol_index,

			file_symbols:bbtree::unsync::BBTreeMap::new(),

			last_updated:chrono::Utc::now(),

			index_version:"1".to_string(),

			index_checksum:String::new(),
		}
		.Into_Row();

		assert!(index.Validate().is_ok());

		assert!(!index.NoticeID.is_empty());

		assert_eq!(CollectSymbols(&index, "alpha", 1).len(), 1);

		assert_eq!(CollectSymbols(&index, "alpha", 2).len(), 2);

		assert_eq!(CollectSymbols(&index, "alpha", 10).len(), 3);

		assert_eq!(CollectSymbols(&index, "BETA", 10).len(), 1);

		assert!(CollectSymbols(&index, "alpha", 0).is_empty());

		assert!(CollectSymbols(&index, "missing", 10).is_empty());
	}

	use crate::{
		Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
		Indexing::{
			FileIndexer::FileIndexer::New::CollectSymbols::Fn as CollectSymbols,
			Scan::ScanDirectory::{
				Matches::MatchesExclude::Fn as MatchesExclude,
				Scan::ScanDirectory::Fn as ScanDirectory,
			},
			State::CreateState::Contract::{
				FileIndex::{ContractFileIndex as FileIndexBody, FileIndexRow as FileIndex},
				SymbolInfo::{ContractSymbolInfo as SymbolInfoBody, SymbolInfoRow as SymbolInfo},
				SymbolKind::ContractSymbolKind as SymbolKind,
				SymbolLocation::{ContractSymbolLocation as SymbolLocationBody, SymbolLocationRow as SymbolLocation},
			},
		},
	};
}
