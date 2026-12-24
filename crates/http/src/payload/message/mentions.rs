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

//! Mention restrictions for outgoing messages.

use std::borrow::Cow;

use cordion_model::role::RoleId;
use cordion_model::user::UserId;
use serde::Serialize;

/// Mention restrictions for a message.
///
/// Discord restricts combining [`parse`](Self::parse) with explicit ID lists.
/// Absent optional fields are omitted during serialization.
///
/// Without `allowed_mentions`, Discord defaults to parsing all mention types
/// for regular messages and only user mentions for webhooks and interactions.
/// To prevent user, role, and `@everyone` mentions from being parsed, send
/// an explicit empty `parse` array and leave the ID lists unset.
/// `AllowedMentions::default()` produces `{}`, not `{"parse":[]}`.
///
/// See [Discord's allowed mentions object][object] for details.
///
/// [object]: https://docs.discord.com/developers/resources/message#allowed-mentions-object
///
/// # Examples
///
/// ```
/// use cordion_http::payload::message::mentions::AllowedMentions;
/// use serde_json::{json, to_value};
///
/// # fn main() -> serde_json::Result<()> {
/// let mentions = AllowedMentions {
///     parse: Some([].as_slice().into()),
///     ..AllowedMentions::default()
/// };
/// assert_eq!(to_value(mentions)?, json!({"parse": []}));
/// # Ok(())
/// # }
/// ```
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct AllowedMentions<'a> {
    /// The mention types to parse from message content.
    ///
    /// To allow only specific user or role IDs, provide the corresponding list
    /// and leave that mention type out of `parse`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parse: Option<Cow<'a, [AllowedMentionType<'a>]>>,

    /// IDs of roles that may be mentioned, up to 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Cow<'a, [RoleId]>>,

    /// IDs of users that may be mentioned, up to 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users: Option<Cow<'a, [UserId]>>,

    /// Whether a reply should mention the author of the replied-to message.
    ///
    /// Discord defaults this to `false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replied_user: Option<bool>,
}

/// A mention type understood by [`AllowedMentions::parse`].
///
/// The documented values are `"roles"`, `"users"`, and `"everyone"`.
#[repr(transparent)]
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(transparent)]
pub struct AllowedMentionType<'a>(Cow<'a, str>);

impl<'a> AllowedMentionType<'a> {
    /// Role mentions.
    pub const ROLES: Self = Self(Cow::Borrowed("roles"));

    /// User mentions.
    pub const USERS: Self = Self(Cow::Borrowed("users"));

    /// `@everyone` and `@here` mentions.
    pub const EVERYONE: Self = Self(Cow::Borrowed("everyone"));

    /// Creates a mention type from borrowed or owned text.
    #[inline]
    #[must_use]
    pub fn new(value: impl Into<Cow<'a, str>>) -> Self {
        Self(value.into())
    }

    /// Returns the mention type as a string.
    #[inline]
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}
