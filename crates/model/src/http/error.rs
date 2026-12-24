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

//! Error bodies returned by Discord's HTTP API.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// An error response returned when an HTTP request fails.
///
/// [`errors`](Self::errors) is present only for form errors introduced in API
/// v8; a plain error response carries just [`message`](Self::message) and
/// [`code`](Self::code). The field is omitted during serialization when `None`.
///
/// See [Discord's error messages][messages] and the
/// [JSON error codes](https://docs.discord.com/developers/topics/opcodes-and-status-codes#json)
/// for the documented codes.
///
/// [messages]: https://docs.discord.com/developers/reference#error-messages
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct ErrorResponse {
    /// A human-readable description of what went wrong.
    pub message: String,

    /// The error code, such as `50014` for an invalid authentication token.
    pub code: u32,

    /// The per-field errors Discord reports for form errors.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub errors: Option<ErrorMessages>,
}

/// The field-level errors of an [`ErrorResponse`].
///
/// Keys are the JSON path of the offending value: a field name, an array index
/// as a string, or `_errors` for the errors of the enclosing key itself.
pub type ErrorMessages = BTreeMap<String, ErrorEntry>;

/// One entry of an [`ErrorMessages`] tree.
///
/// A key either carries the errors of its own value directly, as the `_errors`
/// list, or nests the errors of the fields under it. A key can do both, in which
/// case the `_errors` entry sits next to the nested keys.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(untagged)]
pub enum ErrorEntry {
    /// The errors reported for a key, sent as the `_errors` list.
    Details(Vec<ErrorDetail>),

    /// The errors of the fields under a key.
    Nested(ErrorMessages),
}

/// One error reported for a single field.
///
/// [`code`](Self::code) is a machine-readable identifier such as
/// `BASE_TYPE_REQUIRED`, and [`message`](Self::message) is the human-readable
/// text. Discord adds new messages frequently, so no exhaustive list exists.
///
/// See [Discord's error messages][messages] for details.
///
/// [messages]: https://docs.discord.com/developers/reference#error-messages
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct ErrorDetail {
    /// The machine-readable error code.
    pub code: String,

    /// The human-readable error message.
    pub message: String,
}
