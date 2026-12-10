//! # orca-ipc
//!
//! IPC protocol definitions, serialization, and transport traits for orca-rust.
//!
//! This crate provides:
//! - Request/Response protocol definitions with method namespaces
//! - Serialization (bincode primary, msgpack alternative)
//! - Transport traits for Unix sockets, named pipes, and WebSocket

pub mod protocol;
pub mod serialization;
pub mod transport;

pub use protocol::{Request, Response, Method, Error as ProtocolError};
pub use serialization::{Codec, BincodeCodec, MsgpackCodec};
pub use transport::{Transport, Listener, UnixSocketTransport, NamedPipeTransport, WebSocketTransport};