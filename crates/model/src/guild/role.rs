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

//! Request payloads for the guild role endpoints.
//!
//! See [Discord's guild resource][resource] for details.
//!
//! [resource]: https://docs.discord.com/developers/resources/guild

use serde::{Deserialize, Serialize};

use crate::role::RoleId;

/// The response of `GET /guilds/{guild.id}/roles/member-counts`.
///
/// Discord returns a bare object mapping role IDs to the number of members that
/// hold the role, so this type serializes as that object and does not include
/// the `@everyone` role.
///
/// See [Discord's get guild role member counts endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#get-guild-role-member-counts
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug, Default)]
#[serde(transparent)]
pub struct GuildRoleMemberCounts {
    /// The member count of each role, keyed by role ID.
    pub counts: std::collections::BTreeMap<RoleId, u64>,
}
