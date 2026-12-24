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

//! JSON bodies of the HTTP API that are not resource objects.
//!
//! The HTTP API returns a small number of envelopes that describe the request
//! itself rather than a Discord resource: error bodies, including the
//! field-level errors Discord reports for form errors, and the body of a rate
//! limited response.
//!
//! Rate limit *headers* such as `X-RateLimit-Limit` and `Retry-After` are HTTP
//! headers rather than JSON and are therefore not modeled here.
//!
//! See [Discord's API reference][reference] for details.
//!
//! [reference]: https://docs.discord.com/developers/reference

mod error;
mod rate_limit;

pub use error::{ErrorDetail, ErrorEntry, ErrorMessages, ErrorResponse};
pub use rate_limit::RateLimitResponse;
