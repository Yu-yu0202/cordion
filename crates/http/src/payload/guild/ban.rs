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

//! Payloads for ban endpoints.

use std::borrow::Cow;

use cordion_model::user::UserId;
use serde::Serialize;

/// The body of `POST /guilds/{guild.id}/bans` and
/// `PUT /guilds/{guild.id}/bans/{user.id}`.
///
/// All fields are optional and are omitted during serialization when `None`.
/// See [Discord's create guild ban endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#create-guild-ban
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateGuildBanPayload {
    /// The number of seconds of the user's messages to delete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_message_seconds: Option<u64>,
}

/// The body of `POST /guilds/{guild.id}/bulk-ban`.
///
/// See [Discord's bulk guild ban endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#bulk-guild-ban
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct BulkGuildBanPayload<'a> {
    /// The users to ban, at most 200.
    pub user_ids: Cow<'a, [UserId]>,

    /// The number of seconds of each user's messages to delete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_message_seconds: Option<u64>,
}
