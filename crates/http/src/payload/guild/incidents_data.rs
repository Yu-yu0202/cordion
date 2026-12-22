/*
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the
 * Mozilla Public License, v. 2.0. If a copy of the MPL
 * was not distributed with this file, You can obtain one at
 * https://mozilla.org/MPL/2.0/.
 */

//! Payloads for incidents data endpoints.

use std::time::SystemTime;

use serde::Serialize;

/// The body of `PUT /guilds/{guild.id}/incident-actions`.
///
/// Discord documents both fields as optional and nullable, and states that
/// supplying `null` disables the action. Because a `None` field is therefore a
/// meaningful request rather than an omitted one, each field always
/// serializes, emitting `null` when `None`.
///
/// Both actions may be enabled for at most 24 hours into the future.
///
/// See [Discord's modify guild incident actions endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-incident-actions
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildIncidentActionsPayload {
    /// When invites become enabled again.
    ///
    /// `None` disables the invite restriction, and serializes as `null`.
    #[serde(default, with = "cordion_model::timestamp::option")]
    pub invites_disabled_until: Option<SystemTime>,

    /// When direct messages become enabled again.
    ///
    /// `None` disables the direct message restriction, and serializes as
    /// `null`.
    #[serde(default, with = "cordion_model::timestamp::option")]
    pub dms_disabled_until: Option<SystemTime>,
}
