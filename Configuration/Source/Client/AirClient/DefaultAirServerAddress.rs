/// Default gRPC server address for the Air daemon.
///
/// Port allocation:
///
/// - `50051` - Mountain Vine server
/// - `50052` - Cocoon Vine server
/// - `50053` - Air Vine server (this constant)
pub const Const:&str = "[::1]:50053";
