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

//! Payloads for guild sticker endpoints.

use std::borrow::Cow;

use serde::Serialize;

use crate::patch::Patch;

/// The parameters of `POST /guilds/{guild.id}/stickers`.
///
/// The endpoint sends these fields as `multipart/form-data` together with the
/// sticker file, and returns the created sticker.
///
/// See [Discord's create guild sticker endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/sticker#create-guild-sticker
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGuildStickerPayload<'a> {
    /// The sticker's name, between 2 and 30 characters.
    pub name: Cow<'a, str>,

    /// The sticker's description, empty or between 2 and 100 characters.
    pub description: Cow<'a, str>,

    /// The sticker's autocomplete and suggestion tags.
    pub tags: Cow<'a, str>,
}

/// The body of `PATCH /guilds/{guild.id}/stickers/{sticker.id}`.
///
/// Discord documents every parameter as optional. [`name`](Self::name) and
/// [`tags`](Self::tags) are omitted during serialization when `None`, while
/// [`description`](Self::description) is a [`Patch`]: `Patch::Unchanged` omits
/// it, `Patch::Null` clears it, and `Patch::Set` sets it.
///
/// See [Discord's modify guild sticker endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/sticker#modify-guild-sticker
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildStickerPayload<'a> {
    /// The sticker's name, between 2 and 30 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The sticker's description, empty or between 2 and 100 characters.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub description: Patch<Cow<'a, str>>,

    /// The sticker's autocomplete and suggestion tags.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Cow<'a, str>>,
}
