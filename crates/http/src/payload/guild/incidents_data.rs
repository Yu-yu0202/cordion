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

//! Payloads for incidents data endpoints.

use std::time::SystemTime;

use serde::Serialize;

use crate::patch::Patch;

/// The body of `PUT /guilds/{guild.id}/incident-actions`.
///
/// Discord documents both fields as optional and nullable, and states that
/// supplying `null` disables the action. Each field is a [`Patch`]:
/// `Patch::Unchanged` omits the key, `Patch::Null` disables the action, and
/// `Patch::Set` schedules it.
///
/// Both actions may be enabled for at most 24 hours into the future.
///
/// See [Discord's modify guild incident actions endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#modify-guild-incident-actions
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyGuildIncidentActionsPayload {
    /// When invites become enabled again.
    ///
    /// `Patch::Null` disables the invite restriction.
    #[serde(
        default,
        skip_serializing_if = "Patch::is_unchanged",
        with = "crate::patch::timestamp"
    )]
    pub invites_disabled_until: Patch<SystemTime>,

    /// When direct messages become enabled again.
    ///
    /// `Patch::Null` disables the direct message restriction.
    #[serde(
        default,
        skip_serializing_if = "Patch::is_unchanged",
        with = "crate::patch::timestamp"
    )]
    pub dms_disabled_until: Patch<SystemTime>,
}
