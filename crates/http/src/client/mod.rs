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

//! Bot-authenticated client for the Discord REST API.
//!
//! [`HttpClient::new`] selects [`version::Latest`]. Use
//! [`HttpClient::with_version`] to select an explicit API version when needed.
//! Endpoint methods are listed on [`HttpClient`] and return
//! [`Request`](crate::request::Request) values.
//!
//! # Timeouts and retries
//!
//! [`HttpClientOptions::timeout`] applies to each HTTP attempt. The client also
//! shares a 60-second deadline across its rate-limit waits, attempts to obtain
//! a response, and preparation for retries. Once a successful response is
//! available, reads from its body remain subject to the HTTP attempt's
//! timeout.
//!
//! The client may retry HTTP 429 up to five times after the initial attempt
//! when Discord supplies usable retry information and the request body can
//! be replayed. Other failure statuses and transport errors are returned to the
//! caller. The client does not follow redirects.

pub mod error;
mod execute;
mod inner;
mod replay;
pub mod version;

use std::time::Duration;

pub(crate) use replay::MultipartRequest;
use version::ApiVersion;

const USER_AGENT: &str = concat!(
    "DiscordBot (",
    env!("CARGO_PKG_REPOSITORY"),
    ", ",
    env!("CARGO_PKG_VERSION"),
    ")"
);

/// A client for calling Discord REST endpoints as a bot.
///
/// Clones share their connection pool and rate-limit state. Creating a new
/// client starts a separate pool and rate limiter, even for the same token.
#[derive(Clone, Debug)]
pub struct HttpClient<V: ApiVersion = version::Latest> {
    pub(crate) inner: std::sync::Arc<inner::HttpClientInner>,
    _version: std::marker::PhantomData<fn() -> V>,
}

/// Connection settings for [`HttpClient::new`] and [`HttpClient::with_version`].
///
/// See [`Self::DEFAULT`] for the values used by [`Default`].
#[derive(Clone, Copy, Debug)]
pub struct HttpClientOptions {
    /// The timeout for each HTTP attempt, including connection and response body.
    ///
    /// This does not include time spent waiting for a rate-limit permit before
    /// the attempt starts.
    pub timeout: Duration,
    /// The maximum time spent establishing a connection.
    pub connection_timeout: Duration,
    /// How long a connection may remain idle in the pool.
    pub pool_idle_timeout: Duration,
    /// The maximum number of idle connections retained per host.
    pub pool_max_idle: usize,
}

impl HttpClient<version::Latest> {
    /// Creates a client using [`version::Latest`].
    ///
    /// Pass the bot token without the `Bot ` prefix. Successful construction
    /// does not check the token with Discord.
    ///
    /// # Errors
    ///
    /// Returns [`HttpClientInitError`](error::HttpClientInitError) if the client fails to initialize.
    pub fn new(
        token: impl Into<String>,
        options: HttpClientOptions,
    ) -> Result<HttpClient<version::Latest>, error::HttpClientInitError> {
        Self::with_version(token, options)
    }
}

impl<V: ApiVersion> HttpClient<V> {
    /// Creates a client using the API version `V`.
    ///
    /// This takes the same raw bot token as [`HttpClient::new`].
    ///
    /// # Errors
    ///
    /// Returns [`HttpClientInitError`](error::HttpClientInitError) if the client fails to initialize.
    pub fn with_version(
        token: impl Into<String>,
        options: HttpClientOptions,
    ) -> Result<HttpClient<V>, error::HttpClientInitError> {
        let inner = inner::HttpClientInner::new(token.into(), options)?;
        Ok(HttpClient {
            inner: inner.into(),
            _version: std::marker::PhantomData,
        })
    }
}

impl HttpClientOptions {
    /// Default HTTP client options.
    pub const DEFAULT: Self = Self {
        timeout: Duration::from_secs(5),
        connection_timeout: Duration::from_secs(30),
        pool_idle_timeout: Duration::from_secs(90),
        pool_max_idle: 8,
    };
}

impl Default for HttpClientOptions {
    fn default() -> Self {
        Self::DEFAULT
    }
}
