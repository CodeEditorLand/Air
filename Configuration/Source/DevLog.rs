//! # Air::DevLog: tag-filtered development logging
//!
//! ## What this is
//!
//! `dev_log!` logging controlled by the `Trace` environment variable
//! (`Trace=lifecycle,grpc`, `all`, `short` compressed/deduped, or per-tag);
//! the same tags work in Mountain, Air and Wind/Sky. Tags cover `vfs`, `ipc`,
//! `config`, `lifecycle`, `storage`, `extensions`, `update`, `grpc`,
//! `indexing`, `http`, `daemon`, `security`, `metrics`, `air`, `resilience`
//! and `bootstrap`.
//!
//! ## What it refuses
//!
//! - Output when `Trace` is unset: the daemon stays silent.

use std::sync::OnceLock;

pub use Console::DevLog::{
	AliasPath, AppDataPrefix, Dedup, DedupState, Fn, FlushDedup, IsEnabled, IsShort,
};

/// Log a tagged dev message. Only prints if the tag is enabled via
/// Trace.
///
/// In `short` mode: aliases long paths, deduplicates consecutive identical
/// lines.
#[macro_export]
macro_rules! dev_log {
	($Tag:expr, $($Argument:tt)*) => {
		if $crate::DevLog::IsEnabled($Tag) {
			$crate::DevLog::Fn($Tag, &format!($($Argument)*));
		}
	};
}

// ============================================================================
// OTLP Span Emission - sends spans directly to Jaeger/OTEL collector
// ============================================================================

use std::{
	sync::atomic::{AtomicBool, Ordering},
	time::{SystemTime, UNIX_EPOCH},
};

static OTLPAvailable:AtomicBool = AtomicBool::new(true);

static OTLPTraceID:OnceLock<String> = OnceLock::new();

fn GetTraceID() -> &'static str {
	OTLPTraceID.get_or_init(|| {
		use std::{
			collections::hash_map::DefaultHasher,
			hash::{Hash, Hasher},
		};

		let mut H = DefaultHasher::new();

		std::process::id().hash(&mut H);

		A!(SystemTime::now()
			.duration_since(UNIX_EPOCH)
			|> Map(|Each| Each.as_nanos())
			|> Default)
		.hash(&mut H);

		format!("{:032x}", H.finish() as u128)
	})
}

pub fn NowNano() -> u64 { A!(Nanoseconds(SystemTime::now())) as u64 }

/// Emit an OTLP span to the local collector (Jaeger at 127.0.0.1:4318).
/// Fire-and-forget on a background thread. Stops trying after first failure.
pub fn EmitOTLPSpan(
	Name:&str,

	StartNano:u64,

	EndNano:u64,

	Attributes:&[(&str, &str)],
) {
	if !cfg!(debug_assertions) {
		return;
	}

	if !OTLPAvailable.load(Ordering::Relaxed) {
		return;
	}

	let SpanID = format!("{:016x}", RandomU64());

	let TraceID = GetTraceID().to_string();

	let SpanName = Name.to_string();

	let AttributesJSON:Vec<String> = Attributes
		.iter()
		.map(|(K, V)| {
			format!(
				r#"{{"key":"{}","value":{{"stringValue":"{}"}}}}"#,
				K,
				V.replace('\\', "\\\\").replace('"', "\\\"")
			)
		})
		.collect();

	let IsError = SpanName.contains("error");

	let StatusCode = if IsError { 2 } else { 1 };

	let Payload = format!(
		concat!(
			r#"{{"resourceSpans":[{{"resource":{{"attributes":["#,
			r#"{{"key":"service.name","value":{{"stringValue":"land-editor-air"}}}},"#,
			r#"{{"key":"service.version","value":{{"stringValue":"0.0.1"}}}}"#,
			r#"]}},"scopeSpans":[{{"scope":{{"name":"air.daemon","version":"1.0.0"}},"#,
			r#""spans":[{{"traceID":"{}","spanID":"{}","name":"{}","kind":1,"#,
			r#""startTimeUnixNano":"{}","endTimeUnixNano":"{}","#,
			r#""attributes":[{}],"status":{{"code":{}}}}}]}}]}}]}}"#,
		),
		TraceID,
		SpanID,
		SpanName,
		StartNano,
		EndNano,
		AttributesJSON.join(","),
		StatusCode,
	);

	// Fire-and-forget on a background thread
	std::thread::spawn(move || {
		use std::{
			io::{Read as IORead, Write as IOWrite},
			net::TcpStream,
			time::Duration,
		};

		let Ok(mut Stream) = TcpStream::connect_timeout(
			&std::net::SocketAddr::from(([127, 0, 0, 1], 4318)),
			Duration::from_millis(200),
		) else {
			OTLPAvailable.store(false, Ordering::Relaxed);

			return;
		};

		let _ = Stream.set_write_timeout(Some(Duration::from_millis(200)));

		let _ = Stream.set_read_timeout(Some(Duration::from_millis(200)));

		let HTTPReq = format!(
			"POST /v1/traces HTTP/1.1\r\nHost: \
			 127.0.0.1:4318\r\nContent-Type: \
			 application/json\r\nContent-Length: {}\r\nConnection: \
			 close\r\n\r\n",
			Payload.len()
		);

		if Stream.write_all(HTTPReq.as_bytes()).is_err() {
			return;
		}

		if Stream.write_all(Payload.as_bytes()).is_err() {
			return;
		}

		let mut Buffer = [0u8; 32];

		let _ = Stream.read(&mut Buffer);

		if !(Buffer.starts_with(b"HTTP/1.1 2")
			|| Buffer.starts_with(b"HTTP/1.0 2"))
		{
			OTLPAvailable.store(false, Ordering::Relaxed);
		}
	});
}

fn RandomU64() -> u64 {
	use std::{
		collections::hash_map::DefaultHasher,
		hash::{Hash, Hasher},
	};

	let mut H = DefaultHasher::new();

	std::thread::current().id().hash(&mut H);

	NowNano().hash(&mut H);

	H.finish()
}

/// Convenience macro: emit an OTLP span for an Air daemon handler.
/// Usage: `otel_span!("air:indexFile", StartNano, &[("path", &SomePath)]);`
#[macro_export]
macro_rules! otel_span {
	($Name:expr, $Start:expr, $Attrs:expr) => {
		$crate::DevLog::EmitOTLPSpan(
			$Name,
			$Start,
			$crate::DevLog::NowNano(),
			$Attrs,
		)
	};

	($Name:expr, $Start:expr) => {
		$crate::DevLog::EmitOTLPSpan(
			$Name,
			$Start,
			$crate::DevLog::NowNano(),
			&[],
		)
	};
}
