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

//! Payloads for invite endpoints.
//!
//! [`CreateChannelInvitePayload`] carries creation options. The client builder
//! supports either listing allowed users in JSON or uploading a CSV.
//! [`BulkAddInviteTargetUsersPayload`] and [`BulkDeleteInviteTargetUsersPayload`]
//! change the allowed list of an existing invite; their `user_ids` fields list
//! only the users affected by that operation.

use std::borrow::Cow;

use cordion_model::application::ApplicationId;
use cordion_model::invite::InviteTargetType;
use cordion_model::role::RoleId;
use cordion_model::user::UserId;
use serde::Serialize;

use crate::multipart::Upload;

/// The payload of `POST /channels/{channel.id}/invites`.
///
/// The JSON body is still required when all fields are omitted (`{}`).
/// A CSV upload set through the request builder is sent as a multipart part
/// alongside `payload_json`.
#[derive(Default, Serialize, Debug)]
pub struct CreateChannelInvitePayload<'a> {
    /// Seconds before expiry, from 0 to 604800. `0` means no expiry.
    ///
    /// Discord defaults to 86400.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_age: Option<u32>,

    /// Maximum uses, from 0 to 100. `0` means unlimited uses and is the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_uses: Option<u8>,

    /// Whether the invite only grants temporary membership.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temporary: Option<bool>,

    /// Whether to generate a new invite code rather than reuse one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unique: Option<bool>,

    /// Whether the invite targets a stream or an embedded application.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_type: Option<InviteTargetType>,

    /// The ID of the streaming user for a stream invite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user_id: Option<UserId>,

    /// The ID of the embedded application for an application invite.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_application_id: Option<ApplicationId>,

    /// Up to 1000 users who may see and accept the invite, in place of a CSV upload.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_user_ids: Option<Cow<'a, [UserId]>>,

    /// Roles granted to users who accept the invite, subject to `MANAGE_ROLES`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role_ids: Option<Cow<'a, [RoleId]>>,

    #[serde(skip)]
    pub(crate) target_users_file: Option<Upload>,
}

/// The body of `POST /invites/{invite.code}/target-users/bulk-add`.
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
pub struct BulkAddInviteTargetUsersPayload<'a> {
    /// Up to 1000 user IDs to add.
    pub user_ids: Cow<'a, [UserId]>,
}

/// The body of `POST /invites/{invite.code}/target-users/bulk-delete`.
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
pub struct BulkDeleteInviteTargetUsersPayload<'a> {
    /// Up to 1000 user IDs to remove.
    pub user_ids: Cow<'a, [UserId]>,
}
