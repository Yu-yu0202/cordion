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

//! Payloads for widget endpoints.

use cordion_model::channel::ChannelId;
use serde::Serialize;

use crate::patch::Patch;

/// The body of `PATCH /guilds/{guild.id}/widget`.
///
/// Discord documents that all attributes of the [guild widget settings
/// object][object] may be passed in with JSON. [`enabled`](Self::enabled) is
/// omitted during serialization when `None`, while [`channel_id`](Self::channel_id)
/// is a [`Patch`] so it can be omitted, cleared with `null`, or set.
///
/// See [Discord's modify guild widget endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-widget
/// [object]: https://docs.discord.com/developers/resources/guild#guild-widget-settings-object
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildWidgetPayload {
    /// Whether the widget is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,

    /// The ID of the channel the widget generates an invite to.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub channel_id: Patch<ChannelId>,
}
