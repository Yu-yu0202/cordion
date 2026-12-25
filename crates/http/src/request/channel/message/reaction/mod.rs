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

//! Requests for message reaction operations.

pub mod create;
pub mod delete;
pub mod get;

use std::borrow::Cow;

use cordion_model::emoji::EmojiId;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

/// An emoji used in a reaction request.
///
/// The emoji is percent-encoded into the request path. Custom emojis use
/// Discord's `name:id` format.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReactionEmoji<'a> {
    /// A standard Unicode emoji.
    Unicode(Cow<'a, str>),

    /// A custom Discord emoji.
    Custom {
        /// The emoji's ID.
        id: EmojiId,
        /// The emoji's name.
        name: Cow<'a, str>,
    },
}

impl<'a> ReactionEmoji<'a> {
    /// Creates a new `ReactionEmoji` from a standard Unicode emoji.
    ///
    /// # Examples
    ///
    /// ```
    /// use cordion_http::request::channel::message::reaction::ReactionEmoji;
    ///
    /// let emoji = ReactionEmoji::unicode("👍");
    /// ```
    pub fn unicode(emoji: impl Into<Cow<'a, str>>) -> Self {
        Self::Unicode(emoji.into())
    }

    /// Creates a new `ReactionEmoji` from a custom Discord emoji.
    ///
    /// # Examples
    ///
    /// ```
    /// use cordion_http::request::channel::message::reaction::ReactionEmoji;
    /// use cordion_model::emoji::EmojiId;
    ///
    /// # let emoji_id = EmojiId::new(123456789012345678);
    /// let emoji = ReactionEmoji::custom(emoji_id, "my_custom_emoji");
    /// ```
    pub fn custom(id: EmojiId, name: impl Into<Cow<'a, str>>) -> Self {
        Self::Custom { id, name: name.into() }
    }
}

impl ReactionEmoji<'_> {
    /// Percent-encodes the emoji for the `{emoji}` path parameter.
    pub(crate) fn url_encode(&self) -> String {
        match self {
            Self::Unicode(emoji) => utf8_percent_encode(emoji, NON_ALPHANUMERIC).to_string(),
            Self::Custom { id, name } => {
                use std::fmt::Write as _;

                let mut encoded = String::with_capacity(name.len() * 3 + 3 + 20);

                encoded.extend(utf8_percent_encode(name, NON_ALPHANUMERIC));
                encoded.push_str("%3A");
                _ = write!(encoded, "{id}");

                encoded
            },
        }
    }
}

impl<'a> From<&'a str> for ReactionEmoji<'a> {
    /// Converts a string slice into a Unicode `ReactionEmoji`.
    ///
    /// This is equivalent to [`ReactionEmoji::unicode`]. For custom Discord
    /// emojis, use [`ReactionEmoji::custom`].
    ///
    /// # Examples
    ///
    /// ```
    /// use cordion_http::request::channel::message::reaction::ReactionEmoji;
    ///
    /// let emoji = ReactionEmoji::from("👍");
    /// ```
    fn from(emoji: &'a str) -> Self {
        Self::unicode(emoji)
    }
}
