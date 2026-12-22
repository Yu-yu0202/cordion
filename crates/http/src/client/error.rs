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

//! Errors from creating and using the HTTP client.
//!
//! [`HttpClientInitError`] is returned during local client construction. A
//! token accepted at that stage can still be rejected by Discord when a
//! request is sent. Inspect [`HttpError::Response`] to handle an HTTP status
//! or a Discord error code, and use the standard error source chain to
//! diagnose lower-level failures.

use std::fmt;

use cordion_model::http::{ErrorResponse, RateLimitResponse};

/// An error that occurs when initializing the HTTP client.
#[derive(Debug, thiserror::Error)]
pub enum HttpClientInitError {
    /// The supplied token cannot be represented as an authorization header.
    #[error("invalid bot authorization header")]
    InvalidToken,

    /// The underlying HTTP client could not be initialized.
    #[error("failed to initialize HTTP client")]
    Transport(#[source] TransportError),
}

/// A failure in the HTTP backend while building or sending a request or
/// reading or decoding its response.
///
/// The concrete HTTP backend is an implementation detail. Its diagnostic
/// information is available through the standard error source chain.
#[derive(Debug, thiserror::Error)]
#[error("HTTP transport failed")]
pub struct TransportError {
    #[source]
    source: reqwest::Error,
}

/// An error that occurs while executing a Discord HTTP request.
#[derive(Debug, thiserror::Error)]
pub enum HttpError {
    /// The HTTP backend failed to build or send the request, or to read or
    /// decode the response. This includes malformed JSON on a success response
    /// when the endpoint expects JSON.
    #[error("HTTP transport failed")]
    Transport(#[source] TransportError),

    /// Discord returned an unsuccessful response.
    #[error("Discord returned HTTP {status}")]
    Response {
        /// The HTTP status code.
        status: u16,
        /// The decoded error response body.
        body: ResponseErrorBody,
    },

    /// The client's deadline elapsed while waiting for rate-limit capacity,
    /// executing an attempt, or preparing to retry it.
    #[error("Discord request deadline elapsed")]
    Deadline,

    /// The rate limiter is unavailable.
    #[error("rate limiter unavailable")]
    Limiter,

    /// An I/O operation failed, such as rewinding a file for an upload retry.
    #[error("I/O operation failed")]
    Io(#[from] std::io::Error),

    /// JSON serialization failed while preparing a multipart payload.
    #[error("JSON serialization failed")]
    Serialization(#[from] serde_json::Error),
}

/// The decoded body of an unsuccessful HTTP response.
///
/// The status in [`HttpError::Response`] remains available when Discord sends
/// an empty or unrecognized body or when the client cannot read the body.
#[derive(Debug)]
pub enum ResponseErrorBody {
    /// A structured Discord API error.
    Discord(ErrorResponse),

    /// A rate limit response.
    RateLimit(RateLimitResponse),

    /// An unavailable or unrecognized response body.
    Unknown,
}

impl HttpError {
    pub(crate) fn transport(error: reqwest::Error) -> Self {
        Self::Transport(TransportError { source: error.without_url() })
    }

    pub(crate) fn from_response(status: u16, bytes: Option<&[u8]>) -> Self {
        let body = bytes
            .and_then(|bytes| {
                if status == 429
                    && let Ok(body) = serde_json::from_slice::<RateLimitResponse>(bytes)
                {
                    return Some(ResponseErrorBody::RateLimit(body));
                }

                serde_json::from_slice::<ErrorResponse>(bytes)
                    .ok()
                    .map(ResponseErrorBody::Discord)
            })
            .unwrap_or(ResponseErrorBody::Unknown);

        Self::Response { status, body }
    }
}

impl HttpClientInitError {
    /// Creates an initialization error from the HTTP backend error.
    pub(crate) fn new(source: reqwest::Error) -> Self {
        Self::Transport(TransportError { source: source.without_url() })
    }
}

impl fmt::Display for ResponseErrorBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Discord(body) => {
                write!(f, " ({}): {}", body.code, body.message)
            },
            Self::RateLimit(body) => write!(f, ": {}", body.message),
            Self::Unknown => Ok(()),
        }
    }
}
