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

use cordion_macro::IdTarget;
use serde::{Deserialize, Serialize};

use crate::emoji::EmojiId;
use crate::guild::GuildId;
use crate::id::{Id, Identifiable};
use crate::user::User;

/// The ID of a [`SoundboardSound`].
pub type SoundboardSoundId = Id<SoundboardSound>;

/// A sound that can be played in voice channels.
///
/// Default sounds omit [`guild_id`](Self::guild_id), while guild sounds include
/// it. [`volume`](Self::volume) is a floating-point number from `0` to `1`, so
/// this type implements [`PartialEq`] but not [`Eq`].
///
/// [`emoji_id`](Self::emoji_id) and [`emoji_name`](Self::emoji_name) are always
/// present and serialize as `null` when unused.
///
/// See [Discord's soundboard sound object][object] for details.
///
/// [object]: https://docs.discord.com/developers/resources/soundboard#soundboard-sound-object
#[derive(Clone, PartialEq, IdTarget, Serialize, Deserialize, Debug)]
pub struct SoundboardSound {
    /// The sound's name.
    pub name: String,

    /// The sound's ID.
    pub sound_id: SoundboardSoundId,

    /// The sound's volume, from `0` to `1`.
    pub volume: f64,

    /// The ID of the sound's custom emoji.
    ///
    /// This field is always present and serializes as `null` when the sound
    /// uses a standard emoji or no emoji.
    pub emoji_id: Option<EmojiId>,

    /// The Unicode character of the sound's standard emoji.
    ///
    /// This field is always present and serializes as `null` when the sound
    /// uses a custom emoji or no emoji.
    pub emoji_name: Option<String>,

    /// The guild this sound belongs to.
    ///
    /// Omitted for default soundboard sounds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<GuildId>,

    /// Whether the sound can currently be used.
    ///
    /// This may be `false` because the guild lost the required Server Boosts.
    pub available: bool,

    /// The user who created the sound.
    ///
    /// Only included when the bot has the `CREATE_GUILD_EXPRESSIONS` or
    /// `MANAGE_GUILD_EXPRESSIONS` permission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<User>,
}

impl Identifiable for SoundboardSound {
    #[inline]
    fn id(&self) -> Id<Self> {
        self.sound_id
    }
}

/// The response of `GET /guilds/{guild.id}/soundboard-sounds`.
///
/// See [Discord's list guild soundboard sounds endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/soundboard#list-guild-soundboard-sounds
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct GuildSoundboardSoundList {
    /// The guild's soundboard sounds.
    pub items: Vec<SoundboardSound>,
}
