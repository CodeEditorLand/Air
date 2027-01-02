//! # LibraryAir::Indexing::Store::QueryIndex::Find::CalculateLevenshteinDistance: calculate Levenshtein distance between two strings

/// Calculate Levenshtein distance between two strings
pub fn Fn(s1: &str, s2: &str) -> usize {
	let s1_chars: Vec<char> = s1.chars().collect();

	let s2_chars: Vec<char> = s2.chars().collect();

	let len1 = s1_chars.len();

	let len2 = s2_chars.len();

	// Create a 2D matrix to store distances
	let mut dp = vec![vec![0usize; len2 + 1]; len1 + 1];

	// Initialize the matrix
	for i in 0..=len1 {
		dp[i][0] = i;
	}

	for j in 0..=len2 {
		dp[0][j] = j;
	}

	// Calculate distances
	for i in 1..=len1 {
		for j in 1..=len2 {
			if s1_chars[i - 1] == s2_chars[j - 1] {
				dp[i][j] = dp[i - 1][j - 1];
			} else {
				dp[i][j] =
					1 + dp[i - 1][j].min(dp[i][j - 1]).min(dp[i - 1][j - 1]);
			}
		}
	}

	dp[len1][len2]
}

use std::path::PathBuf;

use regex::Regex;

use crate::{
	AirError,
	Indexing::State::CreateState::Contract::{
		FileIndex::{
			ContractFileIndex as FileIndexBody,
			FileIndexRow as FileIndex,
		},
		FileMetadata::{
			ContractFileMetadata as FileMetadataBody,
			FileMetadataRow as FileMetadata,
		},
	},
	Result,
	dev_log,
};
