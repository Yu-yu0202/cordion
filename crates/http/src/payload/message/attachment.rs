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

//! Attachment metadata for outgoing messages.
//!
//! Use [`AttachmentRequestId::Index`] to refer to an upload in the same
//! multipart request, or [`AttachmentRequestId::Snowflake`] to identify a
//! file already attached to the message being edited. These serialize
//! differently: `Index(0)` writes the number `0` and refers to `files[0]`,
//! while a snowflake writes a decimal string. An index alone does not upload
//! any file contents.

use std::borrow::Cow;
#[cfg(test)]
use std::str::FromStr as _;

use cordion_model::message::AttachmentId;
#[cfg(test)]
use serde::{Deserialize, Deserializer, de::Error as _};
use serde::{Serialize, Serializer};

/// The identifier of an attachment in a message create or edit request.
///
/// Discord accepts either the snowflake of an existing attachment (as a
/// string) or the numeric index of a newly uploaded file matching `files[n]`.
/// The two representations are kept distinct because the numeric form is not a
/// snowflake.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AttachmentRequestId {
    /// An existing attachment's snowflake ID.
    Snowflake(AttachmentId),

    /// The index of a newly uploaded file.
    Index(u64),
}

impl Serialize for AttachmentRequestId {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        match self {
            Self::Snowflake(id) => id.serialize(serializer),
            Self::Index(index) => serializer.serialize_u64(*index),
        }
    }
}

#[cfg(test)]
impl<'de> Deserialize<'de> for AttachmentRequestId {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Snowflake(String),
            Index(u64),
        }

        match Repr::deserialize(deserializer)? {
            Repr::Snowflake(value) => {
                AttachmentId::from_str(&value).map(Self::Snowflake).map_err(D::Error::custom)
            },
            Repr::Index(index) => Ok(Self::Index(index)),
        }
    }
}

/// An attachment in a message create or edit request.
///
/// Unlike [`Attachment`](cordion_model::message::Attachment), this request shape omits server-populated URLs and
/// metadata and adds [`is_spoiler`](Self::is_spoiler). Optional fields are
/// omitted during serialization when `None`.
///
/// See [Discord's attachment request structure][request] for details.
///
/// [request]: https://docs.discord.com/developers/resources/message#attachment-object-attachment-request-structure
#[derive(Clone, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct AttachmentRequest<'a> {
    /// The existing attachment's snowflake or a new upload's index.
    pub id: AttachmentRequestId,

    /// The file's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filename: Option<Cow<'a, str>>,

    /// The file's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<Cow<'a, str>>,

    /// The file's description or alt text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,

    /// The audio or video duration, required for voice messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_secs: Option<f64>,

    /// A base64-encoded waveform, required for voice messages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waveform: Option<Cow<'a, str>>,

    /// Whether the attachment should be marked as a spoiler.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_spoiler: Option<bool>,
}
