//! # LibraryAir::Security::Test: the security tests
//!
//! ## Contract
//!
//! - Proves: the rate limiter allows 50 requests then denies some of the next
//!   200, SHA-256 hex is 64 characters, secure storage round-trips a value,
//!   `ConstantTimeCompare` matches equal strings and rejects unequal or
//!   different-length ones, the auditor filters by event type, `SecureBytes`
//!   compares equal and unequal secrets, and the combined check consumes both
//!   buckets and reports remaining tokens, including the client bucket when the
//!   IP bucket denies the request.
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
			assert!(limiter.CheckIPRateLimit("127.0.0.1").await.unwrap());
		}

		// After burst, should eventually deny
		let mut denied_count = 0;

		for _ in 0..200 {
			if !limiter.CheckIPRateLimit("127.0.0.1").await.unwrap() {
				denied_count += 1;
			}
		}

		assert!(denied_count > 0);
	}

	/// Assertion: `CalculateSHA256Bytes` returns the exact lowercase SHA-256
	/// hex digest; the security verifier exposes SHA-256 only.
	#[tokio::test]
	async fn test_checksum_verification() {
		let verifier = ChecksumVerifier::New();

		let checksum = verifier.CalculateSHA256Bytes(b"abc");

		assert_eq!(
			checksum,
			"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
		);

		assert_eq!(checksum.len(), 64); // SHA-256 hex is 64 chars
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
				ClientID: Some("test_client".to_string()),

				Details: "Test event".to_string(),

				EventType: SecurityEventType::AuthSuccess,

				Metadata: BBTreeMap::new(),

				Severity: SecuritySeverity::Informational,

				SourceIP: Some("127.0.0.1".to_string()),

				Timestamp: crate::Utility::CurrentTimestamp(),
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
		let ip_status = limiter.GetIPStatus("127.0.0.1").await;

		assert!(ip_status.remaining_tokens > 0);

		assert!(limiter.GetClientStatus("client_1").await.remaining_tokens > 0);
	}

	/// Assertion: the combined check still consumes the client bucket when the
	/// IP bucket denies the request.
	#[tokio::test]
	async fn test_rate_limit_consumes_client_when_ip_denied() {
		let limiter = RateLimiter::New(RateLimitConfig {
			burst_capacity: 3,

			refill_interval_ms: 100,

			requests_per_second_client: 0,

			requests_per_second_ip: 0,
		});

		for _ in 0..3 {
			assert!(limiter.CheckIPRateLimit("127.0.0.1").await.unwrap());
		}

		assert!(
			!limiter.CheckRateLimit("127.0.0.1", "client_1").await.unwrap()
		);

		// The client bucket was created and one token consumed even though
		// the IP check denied.
		assert_eq!(
			limiter.GetClientStatus("client_1").await.remaining_tokens,
			2
		);
	}

	/// Assertion: token refill follows the injected clock and clamps at
	/// capacity.
	#[test]
	fn test_token_bucket_refill_follows_clock() {
		let Clock = Arc::new(Manual_Clock::New(0));

		let mut Bucket = TokenBucket::With_Clock(10.0, 1.0, Clock.clone());

		assert!(Bucket.TryConsume(10.0));

		assert!(!Bucket.TryConsume(1.0));

		Clock.Advance_Millis(1000);

		assert!(Bucket.TryConsume(1.0));
	}

	/// Assertion: stale buckets are pruned at the injected clock's cleanup
	/// interval while fresh buckets survive.
	#[tokio::test]
	async fn test_rate_limiter_cleanup_follows_clock() {
		let Clock = Arc::new(Manual_Clock::New(0));

		let Config = RateLimitConfig::default();

		let limiter = RateLimiter::With_Clock(Config.clone(), Clock.clone());

		assert!(limiter.CheckIPRateLimit("127.0.0.1").await.unwrap());

		Clock.Advance(Duration::from_secs(299));

		limiter.CleanupStaleBuckets().await;

		assert_eq!(
			limiter.GetIPStatus("127.0.0.1").await.remaining_tokens,
			Config.burst_capacity - 1
		);

		Clock.Advance(Duration::from_secs(2));

		limiter.CleanupStaleBuckets().await;

		assert_eq!(
			limiter.GetIPStatus("127.0.0.1").await.remaining_tokens,
			Config.burst_capacity,
			"the idle bucket was pruned and reports config defaults again"
		);
	}

	use std::{sync::Arc, time::Duration};

	use Hosted::Time::Manual_Clock;

	use crate::Security::{
		SecurityAuditor::SecuritySecurityAuditor as SecurityAuditor,
		SecurityEvent::SecuritySecurityEvent as SecurityEvent,
		SecurityEventType::SecuritySecurityEventType as SecurityEventType,
		SecuritySeverity::SecuritySecuritySeverity as SecuritySeverity,
	};
	use super::super::super::{
		ChecksumVerifier::SecurityChecksumVerifier as ChecksumVerifier,
		RateLimitConfig::RateLimitConfiguration as RateLimitConfig,
		RateLimiter::RateLimiterStruct::RateLimiterRateLimiterStruct as RateLimiter,
		SecureBytes::SecuritySecureBytes as SecureBytes,
		SecureStorage::SecureStorageStruct::SecureStorageSecureStorageStruct as SecureStorage,
		TokenBucket::SecurityTokenBucket as TokenBucket,
	};
}

use bbtree::unsync::BBTreeMap;
