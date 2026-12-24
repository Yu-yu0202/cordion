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

use serde::{Deserialize, Serialize};

use crate::channel::{Channel, ThreadMember};

/// The response of the archived thread list endpoints.
///
/// Returned by `GET /channels/{channel.id}/threads/archived/public`,
/// `GET /channels/{channel.id}/threads/archived/private`, and
/// `GET /channels/{channel.id}/users/@me/threads/archived/private`.
///
/// See [Discord's list public archived threads endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/channel#list-public-archived-threads
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub struct ArchivedThreads {
    /// The archived threads.
    pub threads: Vec<Channel>,

    /// A thread member for every returned thread the current user has joined.
    pub members: Vec<ThreadMember>,

    /// Whether more threads match the request than were returned.
    pub has_more: bool,
}
