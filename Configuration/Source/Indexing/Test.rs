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
//! - Proves: file metadata, symbol, search, scan, index-result, watch, update
//!   and watcher rows accept valid bodies, reject empty paths or names, line 0,
//!   invalid child rows, negative durations, impossible repair counts and pages
//!   past `total_pages`, and derive stable `NoticeID` identities.
//! - Refuses: the row validators reject the invalid bodies above; assertions
//!   fail the test run.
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
			Enabled: true,

			MaxFileSizeMb: 10,

			FileTypes: vec!["*.rs".to_string()],

			UpdateIntervalMinutes: 30,

			IndexDirectory: String::new(),

			MaxParallelIndexing: 4,
		}
	}

	/// Return the file names of `paths` as lossy strings.
	fn names_of(paths: &[std::path::PathBuf]) -> Vec<String> {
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
	fn symbol_location(name: &str) -> SymbolLocation {
		let Row = SymbolLocationBody {
			file_path: std::path::PathBuf::from("/tmp/a.rs"),

			line: 1,

			symbol: SymbolInfoBody {
				name: name.to_string(),

				kind: SymbolKind::Function,

				line: 1,

				column: 0,

				full_path: name.to_string(),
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
			files: bbtree::unsync::BBTreeMap::new(),

			content_index: bbtree::unsync::BBTreeMap::new(),

			symbol_index,

			file_symbols: bbtree::unsync::BBTreeMap::new(),

			last_updated: chrono::Utc::now(),

			index_version: "1".to_string(),

			index_checksum: String::new(),
		}
		.Into_Row();

		assert!(index.Validate().is_ok());

		assert!(!index.NoticeID.is_empty());

		let mut invalid_index_body = index.Body.clone();

		invalid_index_body.index_version = String::new();

		assert!(invalid_index_body.Into_Row().Validate().is_err());

		assert_eq!(CollectSymbols(&index, "alpha", 1).len(), 1);

		assert_eq!(CollectSymbols(&index, "alpha", 2).len(), 2);

		assert_eq!(CollectSymbols(&index, "alpha", 10).len(), 3);

		assert_eq!(CollectSymbols(&index, "BETA", 10).len(), 1);

		assert!(CollectSymbols(&index, "alpha", 0).is_empty());

		assert!(CollectSymbols(&index, "missing", 10).is_empty());
	}

	/// Assertion: file metadata and symbol rows validate required fields and
	/// derive a NoticeID; empty paths, empty names and line 0 are refused.
	#[test]
	fn file_and_symbol_rows_validate_identity() {
		let metadata = FileMetadataBody {
			checksum: "checksum".to_string(),

			encoding: None,

			indexed_at: chrono::Utc::now(),

			is_symlink: false,

			language: Some("Rust".to_string()),

			line_count: Some(1),

			mime_type: "text/x-rust".to_string(),

			modified: chrono::Utc::now(),

			path: std::path::PathBuf::from("/tmp/a.rs"),

			permissions: "rw-r--r--".to_string(),

			size: 12,

			symbol_count: 0,
		}
		.Into_Row();

		assert!(metadata.Validate().is_ok());

		assert_eq!(metadata.NoticeID, "AirIndexingFileMetadata:/tmp/a.rs");

		let mut invalid_metadata_body = metadata.Body.clone();

		invalid_metadata_body.path = std::path::PathBuf::new();

		assert!(invalid_metadata_body.Into_Row().Validate().is_err());

		let location = symbol_location("alpha");

		assert!(location.Body.symbol.Validate().is_ok());

		assert!(location.NoticeID.starts_with("AirIndexingSymbolLocation:"));

		let mut invalid_symbol_body = SymbolInfoBody {
			column: 0,

			full_path: "alpha".to_string(),

			kind: SymbolKind::Function,

			line: 1,

			name: "alpha".to_string(),
		};

		invalid_symbol_body.line = 0;

		assert!(invalid_symbol_body.clone().Into_Row().Validate().is_err());

		invalid_symbol_body.line = 1;

		invalid_symbol_body.name = String::new();

		assert!(invalid_symbol_body.clone().Into_Row().Validate().is_err());

		invalid_symbol_body.name = "alpha".to_string();

		invalid_symbol_body.full_path = String::new();

		assert!(invalid_symbol_body.Into_Row().Validate().is_err());
	}

	/// Assertion: search query, match, result and paginated rows validate their
	/// children and derive NoticeIDs; line 0, empty paths, invalid children and
	/// pages past total_pages are refused.
	#[test]
	fn search_rows_validate_identity_and_children() {
		let query = SearchQueryBody {
			case_sensitive: false,

			max_results: 10,

			mode: SearchMode::Literal,

			page: 1,

			query: "needle".to_string(),

			regex: None,

			whole_word: false,
		}
		.Into_Row();

		assert!(query.Validate().is_ok());

		assert_eq!(query.NoticeID, "AirIndexingSearchQuery:needle:1");

		let search_match = SearchMatchBody {
			context_after: Vec::new(),

			context_before: Vec::new(),

			line_content: "needle".to_string(),

			line_number: 1,

			match_end: 6,

			match_start: 0,
		}
		.Into_Row();

		assert!(search_match.Validate().is_ok());

		assert_eq!(search_match.NoticeID, "AirIndexingSearchMatch:1:0");

		let mut invalid_match_body = search_match.Body.clone();

		invalid_match_body.line_number = 0;

		assert!(invalid_match_body.clone().Into_Row().Validate().is_err());

		let result = SearchResultBody {
			file_name: "a.rs".to_string(),

			language: None,

			matches: vec![search_match],

			path: "/tmp/a.rs".to_string(),

			relevance: 1.0,
		}
		.Into_Row();

		assert!(result.Validate().is_ok());

		assert_eq!(result.NoticeID, "AirIndexingSearchResult:/tmp/a.rs");

		let mut invalid_result_body = result.Body.clone();

		invalid_result_body.path = String::new();

		assert!(invalid_result_body.Into_Row().Validate().is_err());

		let mut invalid_child_body = result.Body.clone();

		invalid_child_body.matches = vec![invalid_match_body.Into_Row()];

		assert!(invalid_child_body.Into_Row().Validate().is_err());

		let page = PaginatedSearchResultsBody {
			page: 1,

			page_size: 10,

			results: vec![result],

			total_count: 1,

			total_pages: 1,
		}
		.Into_Row();

		assert!(page.Validate().is_ok());

		assert_eq!(page.NoticeID, "AirIndexingPaginatedSearchResults:1");

		let mut invalid_page_body = page.Body.clone();

		invalid_page_body.page = 2;

		assert!(invalid_page_body.Into_Row().Validate().is_err());

		let invalid_result = SearchResultBody {
			file_name: "b.rs".to_string(),

			language: None,

			matches: Vec::new(),

			path: String::new(),

			relevance: 0.0,
		}
		.Into_Row();

		let mut invalid_page_results_body = page.Body.clone();

		invalid_page_results_body.results = vec![invalid_result];

		assert!(invalid_page_results_body.Into_Row().Validate().is_err());
	}

	/// Assertion: directory statistics, symbol statistics and index result rows
	/// validate and carry their stable NoticeIDs.
	#[test]
	fn scan_process_and_index_rows_validate_identity() {
		let directory = DirectoryStatisticsBody {
			directory_count: 1,

			file_count: 2,

			hidden_count: 0,

			total_size: 3,
		}
		.Into_Row();

		assert!(directory.Validate().is_ok());

		assert_eq!(
			directory.NoticeID,
			"AirIndexingDirectoryStatistics:Directory"
		);

		let mut kinds = bbtree::unsync::BBTreeMap::new();

		kinds.insert(SymbolKind::Function, 1);

		let symbols =
			SymbolStatisticsBody { by_kind: kinds, total: 1 }.Into_Row();

		assert!(symbols.Validate().is_ok());

		assert_eq!(symbols.NoticeID, "AirIndexingSymbolStatistics:Symbols");

		let index_result = IndexResultBody {
			duration_seconds: 0.5,

			files_indexed: 1,

			files_with_errors: 0,

			symbols_extracted: 2,

			total_size: 12,
		}
		.Into_Row();

		assert!(index_result.Validate().is_ok());

		assert_eq!(index_result.NoticeID, "AirIndexingIndexResult:Directory");

		let statistics = IndexResultStatisticsBody {
			file_count: 1,

			index_version: "1".to_string(),

			language_counts: bbtree::unsync::BBTreeMap::new(),

			last_updated: chrono::Utc::now(),

			total_size: 12,

			total_symbols: 2,
		}
		.Into_Row();

		assert!(statistics.Validate().is_ok());

		assert_eq!(
			statistics.NoticeID,
			"AirIndexingIndexResultStatistics:Index"
		);
	}

	/// Assertion: watch and update rows validate paths, durations and counts
	/// and derive NoticeIDs; empty paths, negative durations and impossible
	/// repair counts are refused.
	#[test]
	fn watch_and_update_rows_validate_identity() {
		let change = FileChangeInfoBody {
			change_type: FileChangeType::Modified,

			last_seen: std::time::Duration::from_millis(0),

			path: std::path::PathBuf::from("/tmp/a.rs"),

			suppressed_count: 0,
		}
		.Into_Row();

		assert!(change.Validate().is_ok());

		assert_eq!(change.NoticeID, "AirIndexingFileChangeInfo:/tmp/a.rs");

		let mut invalid_change_body = change.Body.clone();

		invalid_change_body.path = std::path::PathBuf::new();

		assert!(invalid_change_body.Into_Row().Validate().is_err());

		let processed = ProcessedChangeBody {
			change_type: FileChangeType::Modified,

			path: std::path::PathBuf::from("/tmp/a.rs"),

			result: ProcessedChangeResult::Success,

			suppressed_count: 1,
		}
		.Into_Row();

		assert!(processed.Validate().is_ok());

		assert_eq!(processed.NoticeID, "AirIndexingProcessedChange:/tmp/a.rs");

		let mut invalid_processed_body = processed.Body.clone();

		invalid_processed_body.path = std::path::PathBuf::new();

		assert!(invalid_processed_body.Into_Row().Validate().is_err());

		let batch = UpdateBatchResultBody {
			duration_seconds: 0.1,

			error_count: 0,

			removed_count: 0,

			total_size: 12,

			updated_count: 1,
		}
		.Into_Row();

		assert!(batch.Validate().is_ok());

		assert_eq!(batch.NoticeID, "AirIndexingUpdateBatchResult:Batch");

		let mut invalid_batch_body = batch.Body.clone();

		invalid_batch_body.duration_seconds = -1.0;

		assert!(invalid_batch_body.Into_Row().Validate().is_err());

		let repair = RepairResultBody {
			duration_seconds: 0.0,

			removed_orphans: 0,

			repaired_files: 0,
		}
		.Into_Row();

		assert!(repair.Validate().is_ok());

		assert_eq!(repair.NoticeID, "AirIndexingWatcherRepairResult:Repair");

		let mut invalid_repair_body = repair.Body.clone();

		invalid_repair_body.repaired_files = 2;

		assert!(invalid_repair_body.Into_Row().Validate().is_err());

		let event =
			WatcherEventResultBody { removed: 1, updated: 2 }.Into_Row();

		assert!(event.Validate().is_ok());

		assert_eq!(event.NoticeID, "AirIndexingWatcherEventResult:Event");

		let status = WatcherStatusBody {
			is_corrupted: false,

			is_running: true,

			pending_count: 0,
		}
		.Into_Row();

		assert!(status.Validate().is_ok());

		assert_eq!(status.NoticeID, "AirIndexingWatcherStatus:Watcher");
	}

	use crate::{
		Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
		Indexing::{
			Background::Background::WatcherStatus::{
				BackgroundWatcherStatus as WatcherStatusBody,
				WatcherStatusRow as WatcherStatus,
			},
			FileIndexer::FileIndexer::New::CollectSymbols::Fn as CollectSymbols,
			IndexResult::{
				IndexResultRow as IndexResult,
				IndexingIndexResult as IndexResultBody,
				Statistics::{
					IndexResultStatistics as IndexResultStatisticsBody,
					IndexResultStatisticsRow as IndexResultStatistics,
				},
			},
			Process::ExtractSymbols::Symbol::SymbolStatistics::{
				SymbolStatisticsRow as SymbolStatistics,
				SymbolSymbolStatistics as SymbolStatisticsBody,
			},
			Scan::ScanDirectory::{
				Matches::{
					DirectoryStatistics::{
						DirectoryStatisticsRow as DirectoryStatistics,
						MatchesDirectoryStatistics as DirectoryStatisticsBody,
					},
					MatchesExclude::Fn as MatchesExclude,
				},
				Scan::ScanDirectory::Fn as ScanDirectory,
			},
			State::CreateState::Contract::{
				FileIndex::{
					ContractFileIndex as FileIndexBody,
					FileIndexRow as FileIndex,
				},
				FileMetadata::{
					ContractFileMetadata as FileMetadataBody,
					FileMetadataRow as FileMetadata,
				},
				SymbolInfo::{
					ContractSymbolInfo as SymbolInfoBody,
					SymbolInfoRow as SymbolInfo,
				},
				SymbolKind::ContractSymbolKind as SymbolKind,
				SymbolLocation::{
					ContractSymbolLocation as SymbolLocationBody,
					SymbolLocationRow as SymbolLocation,
				},
			},
			Store::{
				QueryIndex::Max::{
					PaginatedSearchResults::{
						MaxPaginatedSearchResults as PaginatedSearchResultsBody,
						PaginatedSearchResultsRow as PaginatedSearchResults,
					},
					SearchMatch::{
						MaxSearchMatch as SearchMatchBody,
						SearchMatchRow as SearchMatch,
					},
					SearchMode::MaxSearchMode as SearchMode,
					SearchQuery::{
						MaxSearchQuery as SearchQueryBody,
						SearchQueryRow as SearchQuery,
					},
					SearchResult::{
						MaxSearchResult as SearchResultBody,
						SearchResultRow as SearchResult,
					},
				},
				UpdateIndex::{
					Update::UpdateBatchResult::{
						UpdateBatchResultRow as UpdateBatchResult,
						UpdateUpdateBatchResult as UpdateBatchResultBody,
					},
					Watcher::{
						RepairResult::{
							RepairResultRow as RepairResult,
							WatcherRepairResult as RepairResultBody,
						},
						WatcherEventResult::{
							WatcherEventResultRow as WatcherEventResult,
							WatcherWatcherEventResult as WatcherEventResultBody,
						},
					},
				},
			},
			Watch::{
				Handle::{
					FileChangeInfo::{
						FileChangeInfoRow as FileChangeInfo,
						HandleFileChangeInfo as FileChangeInfoBody,
					},
					FileChangeType::HandleFileChangeType as FileChangeType,
					ProcessedChangeResult::HandleProcessedChangeResult as ProcessedChangeResult,
				},
				Processed::ProcessedChange::{
					ProcessedChangeRow as ProcessedChange,
					ProcessedProcessedChange as ProcessedChangeBody,
				},
			},
		},
	};
}
