//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::Support::Wait_Until: poll a condition until it holds or the test deadline expires

/// Poll `Condition` until it holds or the test deadline expires.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Test) async fn Fn<
	F,
>(
	Condition: F,
) where
	F: Fn() -> bool, {
	tokio::time::timeout(Duration::from_secs(10), async {
		loop {
			if Condition() {
				break;
			}

			tokio::time::sleep(Duration::from_millis(5)).await;
		}
	})
	.await
	.expect("condition was not reached before the test deadline");
}

use std::time::Duration;
