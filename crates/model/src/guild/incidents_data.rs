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

use std::time::SystemTime;

use serde::{Deserialize, Serialize};

/// Incident data for a guild, describing temporary restrictions and detected
/// raids or spam.
///
/// `invites_disabled_until` and `dms_disabled_until` are required fields that may
/// be `null`; the detection timestamps are optional and omitted when unknown.
///
/// See [Discord's incidents data object][object] for details.
///
/// [object]: https://docs.discord.com/developers/resources/guild#incidents-data-object
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct IncidentsData {
    /// When invites become enabled again, or `None` if they are not restricted.
    #[serde(with = "crate::timestamp::option")]
    pub invites_disabled_until: Option<SystemTime>,

    /// When direct messages become enabled again, or `None` if they are not
    /// restricted.
    #[serde(with = "crate::timestamp::option")]
    pub dms_disabled_until: Option<SystemTime>,

    /// When Discord detected DM spam, if any.
    #[serde(
        default,
        with = "crate::timestamp::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub dm_spam_detected_at: Option<SystemTime>,

    /// When Discord detected a raid, if any.
    #[serde(
        default,
        with = "crate::timestamp::option",
        skip_serializing_if = "Option::is_none"
    )]
    pub raid_detected_at: Option<SystemTime>,
}
