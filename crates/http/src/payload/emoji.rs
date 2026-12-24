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

//! Payloads for guild and application emoji endpoints.

use std::borrow::Cow;

use cordion_model::role::RoleId;
use serde::Serialize;

use crate::patch::Patch;

/// The body of `POST /guilds/{guild.id}/emojis`.
///
/// [`name`](Self::name) and [`image`](Self::image) are required by Discord.
/// [`roles`](Self::roles) is optional and omitted during serialization when
/// `None`.
///
/// [`image`](Self::image) carries image data as a [Data URI scheme] string, for
/// example `data:image/png;base64,BASE64_ENCODED_PNG_IMAGE_DATA`. Discord
/// accepts JPEG, PNG, GIF, WebP, and AVIF uploads of at most 256 KiB and
/// requires a 128x128 image.
///
/// See [Discord's create guild emoji endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/emoji#create-guild-emoji
/// [Data URI scheme]: https://docs.discord.com/developers/reference#image-data
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGuildEmojiPayload<'a> {
    /// The emoji's name.
    pub name: Cow<'a, str>,

    /// The 128x128 emoji image as image data.
    pub image: Cow<'a, str>,

    /// The role IDs allowed to use this emoji.
    ///
    /// Discord's parameter table lists this as a plain array of snowflakes
    /// rather than a nullable one, while the emoji object marks it optional. It
    /// is modeled as optional because an omitted array and an empty array both
    /// make the emoji available to everyone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Cow<'a, [RoleId]>>,
}

/// The body of `PATCH /guilds/{guild.id}/emojis/{emoji.id}`.
///
/// Discord documents every parameter of this endpoint as optional.
/// [`name`](Self::name) is omitted during serialization when `None`, while
/// [`roles`](Self::roles) is a [`Patch`]: `Patch::Unchanged` omits it,
/// `Patch::Null` sends `null`, and `Patch::Set` sets it.
///
/// See [Discord's modify guild emoji endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/emoji#modify-guild-emoji
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildEmojiPayload<'a> {
    /// The emoji's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The role IDs allowed to use this emoji.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub roles: Patch<Cow<'a, [RoleId]>>,
}

/// The body of `POST /applications/{application.id}/emojis`.
///
/// [`name`](Self::name) and [`image`](Self::image) are required by Discord.
///
/// [`image`](Self::image) carries image data as a [Data URI scheme] string, for
/// example `data:image/png;base64,BASE64_ENCODED_PNG_IMAGE_DATA`. Discord
/// accepts JPEG, PNG, GIF, WebP, and AVIF uploads of at most 256 KiB and
/// requires a 128x128 image.
///
/// See [Discord's create application emoji endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/emoji#create-application-emoji
/// [Data URI scheme]: https://docs.discord.com/developers/reference#image-data
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateApplicationEmojiPayload<'a> {
    /// The emoji's name.
    pub name: Cow<'a, str>,

    /// The 128x128 emoji image as image data.
    pub image: Cow<'a, str>,
}

/// The body of `PATCH /applications/{application.id}/emojis/{emoji.id}`.
///
/// Discord documents [`name`](Self::name) as the only parameter of this
/// endpoint, so it is omitted during serialization when `None`.
///
/// See [Discord's modify application emoji endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/emoji#modify-application-emoji
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyApplicationEmojiPayload<'a> {
    /// The emoji's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,
}
