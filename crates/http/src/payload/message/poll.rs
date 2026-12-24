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

//! Poll creation data for outgoing messages.

use std::borrow::Cow;

use cordion_model::message::{PollAnswer, PollLayoutType, PollMedia};
use serde::Serialize;

/// A poll in an interaction callback's message data.
///
/// This is the request shape: it carries
/// [`duration`](Self::duration) instead of the response's `expiry`.
/// Optional fields are omitted during serialization when `None`.
///
/// See [Discord's poll create request object][object] for details.
///
/// [object]: https://docs.discord.com/developers/resources/poll#poll-create-request-object
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct PollCreatePayload<'a> {
    /// The poll question.
    pub question: Cow<'a, PollMedia>,

    /// The available answers, up to ten.
    pub answers: Cow<'a, [PollAnswer]>,

    /// How long the poll stays open, in hours.
    ///
    /// Discord defaults this to 24 and caps it at 32 days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<u16>,

    /// Whether users can select multiple answers.
    ///
    /// Discord defaults this to `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_multiselect: Option<bool>,

    /// The poll's layout, serialized as `layout_type`.
    #[serde(
        rename = "layout_type",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub layout_type: Option<PollLayoutType>,
}
