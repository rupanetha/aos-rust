#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]
#![warn(clippy::all)]

extern crate alloc;

use alloc::{string::String, vec::Vec, collections::BTreeMap};

pub mod message;
pub mod environment;
pub mod process;
pub mod handlers;
pub mod errors;
pub mod memory;

pub use message::*;
pub use environment::*;
pub use process::*;
pub use handlers::*;
pub use errors::*;
pub use memory::*;

pub type JsonValue = serde_json::Value;
pub type TagMap = BTreeMap<String, String>;
pub type ProcessId = String;
pub type MessageId = String;
pub type WalletAddress = String;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AOS_PROTOCOL_VERSION: &str = "0.1.0";
pub const MAX_MESSAGE_SIZE: usize = 1024 * 1024;
pub const MAX_TAGS_PER_MESSAGE: usize = 100;
pub const MAX_TAG_NAME_LENGTH: usize = 100;
pub const MAX_TAG_VALUE_LENGTH: usize = 1000;

