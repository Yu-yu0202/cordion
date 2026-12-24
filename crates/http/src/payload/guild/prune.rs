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

//! Payloads for prune endpoints.

use std::borrow::Cow;

use cordion_model::role::RoleId;
use serde::Serialize;

/// The body of `POST /guilds/{guild.id}/prune`.
///
/// See [Discord's begin guild prune endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#begin-guild-prune
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct BeginGuildPrunePayload<'a> {
    /// The number of days to prune, between 1 and 30.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days: Option<u64>,

    /// Whether to compute and return the prune count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compute_prune_count: Option<bool>,

    /// The roles to include in the prune.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include_roles: Option<Cow<'a, [RoleId]>>,

    /// The reason for the prune.
    ///
    /// Discord deprecated this field in favor of the `X-Audit-Log-Reason`
    /// header.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<Cow<'a, str>>,
}
