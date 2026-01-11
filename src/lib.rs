//! # FluxTokens SDK
//!
//! Official Rust SDK for the FluxTokens API - Access GPT-4.1, Gemini 2.5 and more
//! at 30% lower cost than competitors.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use fluxtokens::{Client, ChatCompletionRequest, Message};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), fluxtokens::Error> {
//!     let client = Client::new("sk-flux-your-api-key");
//!
//!     let response = client.chat().completions().create(
//!         ChatCompletionRequest::new("gpt-4.1-mini")
//!             .messages(vec![
//!                 Message::user("Hello!")
//!             ])
//!     ).await?;
//!
//!     println!("{}", response.choices[0].message.content.as_ref().unwrap());
//!     Ok(())
//! }
//! ```

mod client;
mod error;
mod models;
mod types;

pub use client::Client;
pub use error::Error;
pub use models::{ModelInfo, MODELS};
pub use types::*;

/// Default base URL for the FluxTokens API
pub const DEFAULT_BASE_URL: &str = "https://api.fluxtokens.io";

/// Default timeout in seconds
pub const DEFAULT_TIMEOUT: u64 = 30;

/// Default maximum retries
pub const DEFAULT_MAX_RETRIES: u32 = 2;
