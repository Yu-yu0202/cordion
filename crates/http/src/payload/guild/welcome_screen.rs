/*
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

//! Payloads for welcome screen endpoints.

use std::borrow::Cow;

use cordion_model::guild::WelcomeScreenChannel;
use serde::Serialize;

/// The body of `PATCH /guilds/{guild.id}/welcome-screen`.
///
/// Discord documents every parameter of this endpoint as optional and nullable,
/// so every field is omitted during serialization when `None` and an omitted
/// field leaves the welcome screen unchanged. Because omission means "leave
/// unchanged", the fields Discord documents as nullable cannot be cleared by
/// sending `null` through this type.
///
/// See [Discord's modify guild welcome screen endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-welcome-screen
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildWelcomeScreenPayload<'a> {
    /// Whether the welcome screen is enabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,

    /// The channels linked in the welcome screen and their display options.
    ///
    /// Discord allows at most five entries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub welcome_channels: Option<Cow<'a, [WelcomeScreenChannel]>>,

    /// The server description to show in the welcome screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Cow<'a, str>>,
}
