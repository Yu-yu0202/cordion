/*
 * SPDX-License-Identifier: MPL-2.0
 *
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

//! Discord HTTP API transport and request support.
//!
//! Use [`HttpClient`](client::HttpClient) to call the implemented Discord REST
//! endpoints. [`payload`] provides outgoing body types, including for some
//! endpoints that do not yet have an `HttpClient` method. [`cordion_model`]
//! supplies resource and response types such as
//! [`User`](cordion_model::user::User) and [`Channel`](cordion_model::channel::Channel).
//!
//! # Making a request
//!
//! Create a client with a bot token, then await the
//! [`Request`](request::Request) returned by an endpoint method. The token
//! should be supplied without the `Bot ` prefix. Reuse the client or clone it
//! to share connections and rate-limit state.
//!
//! # Examples
//!
//! ```no_run
//! use cordion_http::client::{HttpClient, HttpClientOptions};
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let token = std::env::var("DISCORD_BOT_TOKEN")?;
//! let client = HttpClient::new(token, HttpClientOptions::default())?;
//! let bot = client.get_current_user().await?;
//! println!("Signed in as {}", bot.username);
//! # Ok(())
//! # }
//! ```
//!
//! # Module map
//!
//! | Module | Contents |
//! | - | - |
//! | [`client`] | Client construction, API versions, and request errors. |
//! | [`request`] | Endpoint methods and their awaitable request builders. |
//! | [`payload`] | Serde types for outgoing REST bodies, with borrowed inputs where supported. |
//! | [`patch`] | Three-state values for fields that distinguish omission from `null`. |
//! | [`multipart`] | File inputs for request builders that support uploads. |
//!
//! See [`client`] for timeout and retry behavior, and
//! [`client::error::HttpError`] for the distinction between an unsuccessful
//! Discord response and a failure to send or decode a request.
//!
//! See [Discord's API documentation](https://docs.discord.com/developers) for
//! the authoritative endpoint definitions and behavior.

pub mod client;

pub mod multipart;
pub mod patch;
pub mod payload;
pub mod rate_limiter;
pub mod request;
mod route;
