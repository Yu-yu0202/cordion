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

//! Bodies returned when an HTTP request exceeds a rate limit.

use std::time::Duration;

use serde::{Deserialize, Serialize};

/// The body of an HTTP 429 response.
///
/// [`retry_after`](Self::retry_after) is a number of seconds on the wire, and is
/// exposed as a [`Duration`]. Discord recommends relying on the `Retry-After`
/// response header or this field, and sends the normal rate limit headers
/// alongside the body.
///
/// See [Discord's rate limit response structure][response] for details.
///
/// [response]: https://docs.discord.com/developers/topics/rate-limits#rate-limit-response-structure
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct RateLimitResponse {
    /// A message saying the request is being rate limited.
    pub message: String,

    /// The number of seconds to wait before submitting another request.
    #[serde(with = "seconds")]
    pub retry_after: Duration,

    /// Whether the request hit the global rate limit instead of a per-route
    /// limit.
    pub global: bool,

    /// The error code Discord reports for some limits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<u32>,
}

/// Serde support for decimal seconds sent as a [`Duration`].
mod seconds {
    use std::time::Duration;

    use serde::{Deserialize, Deserializer, Serializer};

    /// Serializes `duration` as its total number of seconds.
    ///
    /// Sub-second precision is carried by the fractional part of the wire
    /// value, so it is preserved.
    pub(super) fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_f64(duration.as_secs_f64())
    }

    /// Deserializes a number of seconds into a [`Duration`].
    pub(super) fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        let seconds = f64::deserialize(deserializer)?;

        if !seconds.is_finite() || seconds < 0.0 {
            return Result::Err(serde::de::Error::custom(
                "rate limit seconds must be a non-negative finite number",
            ));
        }

        Ok(Duration::from_secs_f64(seconds))
    }
}
