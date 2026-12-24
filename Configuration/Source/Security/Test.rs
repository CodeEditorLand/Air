//! # LibraryAir::Security::Test: the security tests
//!
//! ## Contract
//!
//! - Proves: the rate limiter allows 50 requests then denies some of the next
//!   200, SHA-256 hex is 64 characters, secure storage round-trips a value,
//!   `ConstantTimeCompare` matches equal strings and rejects unequal or
//!   different-length ones, the auditor filters by event type, `SecureBytes`
//!   compares equal and unequal secrets, and the combined check consumes both
//!   buckets and reports remaining tokens.
//! - Refuses: nothing at this level; assertions fail the test run.
//!
//! ## Limits
//!
//! - The whole module is behind `#[cfg(test)]`.
//!
//! Test harness: the cases live in one module and their names are test
//! identities.

#[cfg(test)]
mod Test {

	/// Assertion: 50 IP checks are allowed and at least one of the next 200 is
	/// denied.
	#[tokio::test]
	async fn test_rate_limiter() {
		let limiter = RateLimiter::New(RateLimitConfig::default());

		// Should allow requests within limit
		for _ in 0..50 {
			assert!(limiter.CheckIpRateLimit("127.0.0.1").await.unwrap());
		}

		// After burst, should eventually deny
		let mut denied_count = 0;

		for _ in 0..200 {
			if !limiter.CheckIpRateLimit("127.0.0.1").await.unwrap() {
				denied_count += 1;
			}
		}

		assert!(denied_count > 0);
	}

	/// Assertion: `CalculateSha256Bytes` returns a non-empty 64-character hex
	/// string.
	#[tokio::test]
	async fn test_checksum_verification() {
		let verifier = ChecksumVerifier::New();

		let checksum = verifier.CalculateSha256Bytes(b"test data");

		assert_eq!(checksum.len(), 64); // SHA-256 hex is 64 chars

		assert!(!checksum.is_empty());
	}

	/// Assertion: storing then retrieving a value returns the same string.
	#[tokio::test]
	async fn test_secure_storage() {
		let storage =
			SecureStorage::New(vec![1u8; 32], SecurityAuditor::new(100));

		storage.Store("test_key", "secret_value").await.unwrap();

		assert_eq!(
			storage.Retrieve("test_key").await.unwrap(),
			Some("secret_value".to_string())
		);
	}

	/// Assertion: equal strings compare true; unequal and different-length
	/// strings compare false.
	#[tokio::test]
	async fn test_constant_time_comparison() {
		let verifier = ChecksumVerifier::New();

		// Test equal strings
		assert!(verifier.ConstantTimeCompare("abc123", "abc123"));

		// Test unequal strings
		assert!(!verifier.ConstantTimeCompare("abc123", "def456"));

		// Test different lengths
		assert!(!verifier.ConstantTimeCompare("abc", "abcd"));
	}

	/// Assertion: one logged `AuthSuccess` event is returned by the type
	/// filter.
	#[tokio::test]
	async fn test_security_auditor() {
		let auditor = SecurityAuditor::new(10);

		auditor
			.LogEvent(SecurityEvent {
				ClientID:Some("test_client".to_string()),

				Details:"Test event".to_string(),

				EventType:SecurityEventType::AuthSuccess,

				Metadata:HashMap::new(),

				Severity:SecuritySeverity::Informational,

				SourceIp:Some("127.0.0.1".to_string()),

				Timestamp:crate::Utility::CurrentTimestamp(),
			})
			.await;

		let Events =
			auditor.GetEvents(Some(SecurityEventType::AuthSuccess), None).await;

		assert_eq!(Events.len(), 1);

		assert_eq!(Events[0].EventType, SecurityEventType::AuthSuccess);
	}

	/// Assertion: equal secrets compare true and a different secret compares
	/// false.
	#[tokio::test]
	async fn test_secure_bytes() {
		let bytes1 = SecureBytes::FromStr("secret_password");

		assert!(
			bytes1.ConstantTimeEqual(&SecureBytes::FromStr("secret_password"))
		);

		assert!(
			!bytes1
				.ConstantTimeEqual(&SecureBytes::FromStr("different_password"))
		);
	}

	/// Assertion: the combined check allows the first request and both status
	/// snapshots report tokens remaining.
	#[tokio::test]
	async fn test_rate_limit_combined() {
		let limiter = RateLimiter::New(RateLimitConfig::default());

		// Check combined rate limit
		let allowed =
			limiter.CheckRateLimit("127.0.0.1", "client_1").await.unwrap();

		assert!(allowed);

		// Get status
		let ip_status = limiter.GetIpStatus("127.0.0.1").await;

		assert!(ip_status.remaining_tokens > 0);

		assert!(limiter.GetClientStatus("client_1").await.remaining_tokens > 0);
	}

	use std::collections::HashMap;

	use crate::Security::SecurityAuditor::Struct as SecurityAuditor;
use crate::Security::SecurityEvent::Struct as SecurityEvent;
use crate::Security::SecurityEventType::Enum as SecurityEventType;
use crate::Security::SecuritySeverity::Enum as SecuritySeverity;
	use super::super::super::ChecksumVerifier::Struct as ChecksumVerifier;
use super::super::super::RateLimitConfig::Struct as RateLimitConfig;
use super::super::super::RateLimiter::RateLimiterStruct::Struct as RateLimiter;
use super::super::super::SecureBytes::Struct as SecureBytes;
use super::super::super::SecureStorage::SecureStorageStruct::Struct as SecureStorage;
}
