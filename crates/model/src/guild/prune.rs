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

//! Prune count response and request payloads for the guild prune endpoints.
//!
//! See [Discord's guild resource][resource] for details.
//!
//! [resource]: https://docs.discord.com/developers/resources/guild

use serde::{Deserialize, Serialize};

/// The response of `GET` and `POST /guilds/{guild.id}/prune`.
///
/// [`pruned`](Self::pruned) is `null` when the count is not computed or a prune
/// did not run, so `None` is serialized as `null`.
///
/// See [Discord's get guild prune count endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/guild#get-guild-prune-count
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct GuildPruneCount {
    /// The number of members that were or would be removed, when computed.
    #[serde(default)]
    pub pruned: Option<u64>,
}
