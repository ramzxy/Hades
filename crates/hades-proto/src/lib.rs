use std::net::SocketAddr;
mod error;
mod frame;
use serde::{Deserialize, Serialize};

pub use error::ProtocolError;
pub use frame::{Frame, MAX_FRAME_SIZE};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Process {
    pub command_line: String,
    pub executable_path: String,
    pub parent_pid: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum AccessType {
    Read,
    Write,
    Delete,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct FileAccess {
    pub file_path: String,
    pub access_type: AccessType,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Protocol {
    Tcp,
    Udp,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Incoming,
    Outgoing,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct NetworkConnection {
    pub protocol: Protocol,
    pub direction: Direction,
    pub local: SocketAddr,
    pub remote: SocketAddr,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RawEvent {
    Process(Process),
    FileAccess(FileAccess),
    NetworkConnection(NetworkConnection),
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Event {
    pub pid: u32,
    /// Nanoseconds since guest boot, monotonic. Ordering only, not a date.
    pub timestamp: u64,
    pub raw_event: RawEvent,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GuestMessage {
    Ready,
    Event(Event),
}
