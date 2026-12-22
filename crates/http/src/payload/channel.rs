/*
 * SPDX-License-Identifier: MPL-2.0
 *
 * Copyright (c) 2026 Yu-yu0202
 *
 * This Source Code Form is subject to the terms of the Mozilla Public License,
 * v. 2.0. If a copy of the MPL was not distributed with this file, You can
 * obtain one at https://mozilla.org/MPL/2.0/.
 */

//! Payloads for channel endpoints.

pub mod modify;
pub mod thread;

use std::borrow::Cow;

use cordion_model::channel::{ChannelId, OverwriteType};
use cordion_model::permission::Permission;
use serde::Serialize;

/// The body of `POST /channels/{channel.id}/followers`.
#[derive(Clone, Copy, Serialize, Debug)]
pub struct FollowChannelPayload {
    /// The target channel that will receive announcements.
    pub webhook_channel_id: ChannelId,
}

/// The body of `PUT /channels/{channel.id}/voice-status`.
#[derive(Default, Serialize, Debug)]
pub struct VoiceStatusPayload<'a> {
    /// The new status (up to 500 characters), or `None` to send `null` and clear it.
    pub status: Option<Cow<'a, str>>,
}

/// The body of `PUT /channels/{channel.id}/permissions/{overwrite.id}`.
///
/// Discord treats `null` permission bitfields as `"0"`.
#[derive(Clone, Copy, Serialize, Debug)]
pub struct EditChannelPermissionsPayload {
    /// The permissions explicitly allowed. `None` is sent as `null`.
    pub allow: Option<Permission>,

    /// The permissions explicitly denied. `None` is sent as `null`.
    pub deny: Option<Permission>,

    /// Whether the overwrite targets a member or a role.
    #[serde(rename = "type")]
    pub kind: OverwriteType,
}
