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

//! Payloads for soundboard endpoints.

use std::borrow::Cow;

use cordion_model::emoji::EmojiId;
use cordion_model::guild::{GuildId, SoundboardSoundId};
use serde::Serialize;

use crate::patch::Patch;

/// The body of `POST /guilds/{guild.id}/soundboard-sounds`.
///
/// Discord documents [`name`](Self::name) and [`sound`](Self::sound) as
/// required and the remaining fields as optional, so the optional fields are
/// omitted during serialization when `None`. An omitted
/// [`volume`](Self::volume) defaults to `1`.
///
/// [`sound`](Self::sound) carries the sound as a `data:` URI whose payload is
/// the base64-encoded MP3 or Ogg data, in the same shape as Discord's
/// [image data]. Discord limits a soundboard sound to 512 KiB and 5.2 seconds.
///
/// See [Discord's create guild soundboard sound endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/soundboard#create-guild-soundboard-sound
/// [image data]: https://docs.discord.com/developers/reference#image-data
#[derive(Clone, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGuildSoundboardSoundPayload<'a> {
    /// The sound's name, between 2 and 32 characters.
    pub name: Cow<'a, str>,

    /// The sound's MP3 or Ogg data as a `data:` URI with a base64 payload.
    pub sound: Cow<'a, str>,

    /// The sound's volume, from `0` to `1`.
    ///
    /// Discord documents this field as optional and nullable, and defaults an
    /// omitted value to `1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<f64>,

    /// The ID of the sound's custom emoji.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_id: Option<EmojiId>,

    /// The Unicode character of the sound's standard emoji.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emoji_name: Option<Cow<'a, str>>,
}

/// The body of `PATCH /guilds/{guild.id}/soundboard-sounds/{sound.id}`.
///
/// Discord documents every parameter of this endpoint as optional. Nullable
/// fields use [`Patch`]: `Patch::Unchanged` omits the key and leaves the sound
/// unchanged, `Patch::Null` sends `null`, and `Patch::Set` sets the value.
/// [`name`](Self::name) is omitted during serialization when `None`.
///
/// See [Discord's modify guild soundboard sound endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/soundboard#modify-guild-soundboard-sound
#[derive(Clone, PartialEq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildSoundboardSoundPayload<'a> {
    /// The sound's name, between 2 and 32 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<Cow<'a, str>>,

    /// The sound's volume, from `0` to `1`.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub volume: Patch<f64>,

    /// The ID of the sound's custom emoji.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub emoji_id: Patch<EmojiId>,

    /// The Unicode character of the sound's standard emoji.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub emoji_name: Patch<Cow<'a, str>>,
}

/// The body of `POST /channels/{channel.id}/send-soundboard-sound`.
///
/// Discord documents [`sound_id`](Self::sound_id) as required and
/// [`source_guild_id`](Self::source_guild_id) as optional, so the optional
/// field is omitted during serialization when `None`.
///
/// See [Discord's send soundboard sound endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/soundboard#send-soundboard-sound
#[derive(Clone, Copy, PartialEq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct SendSoundboardSoundPayload {
    /// The ID of the soundboard sound to play.
    pub sound_id: SoundboardSoundId,

    /// The ID of the guild the soundboard sound is from.
    ///
    /// Required to play sounds from a different guild than the voice channel's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_guild_id: Option<GuildId>,
}
