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

//! Wire-format tests for outgoing HTTP payloads.

use std::borrow::Cow;

use cordion_http::patch::Patch;
use cordion_http::payload::channel::{
    EditChannelPermissionsPayload, FollowChannelPayload, VoiceStatusPayload,
};
use cordion_http::payload::invite::{
    BulkAddInviteTargetUsersPayload, BulkDeleteInviteTargetUsersPayload, CreateChannelInvitePayload,
};
use cordion_model::channel::{ChannelId, OverwriteType};
use cordion_model::permission::Permission;
use cordion_model::user::UserId;
use serde_json::json;

#[test]
fn channel_payloads_match_wire_format() -> serde_json::Result<()> {
    let status = String::from("live now");
    let active = VoiceStatusPayload {
        status: Patch::Set(Cow::Borrowed(status.as_str())),
    };
    assert_eq!(serde_json::to_value(active)?, json!({"status": "live now"}));
    assert_eq!(serde_json::to_value(VoiceStatusPayload::default())?, json!({"status": null}));
    assert_eq!(
        serde_json::to_value(VoiceStatusPayload { status: Patch::Unchanged })?,
        json!({})
    );

    let follow = FollowChannelPayload {
        webhook_channel_id: ChannelId::new(41_771_983_429_993_001),
    };
    assert_eq!(
        serde_json::to_value(follow)?,
        json!({"webhook_channel_id": "41771983429993001"})
    );

    let edit = EditChannelPermissionsPayload {
        allow: Some(Permission::VIEW_CHANNEL),
        deny: None,
        kind: OverwriteType::MEMBER,
    };
    assert_eq!(serde_json::to_value(edit)?, json!({"allow": "1024", "deny": null, "type": 1}));
    let empty = EditChannelPermissionsPayload {
        allow: None,
        deny: None,
        kind: OverwriteType::ROLE,
    };
    assert_eq!(serde_json::to_value(empty)?, json!({"allow": null, "deny": null, "type": 0}));
    Ok(())
}

#[test]
fn invite_payloads_match_wire_format() -> serde_json::Result<()> {
    assert_eq!(serde_json::to_value(CreateChannelInvitePayload::default())?, json!({}));

    let users = [UserId::new(41_771_983_429_993_000)];
    let add = BulkAddInviteTargetUsersPayload { user_ids: Cow::Borrowed(&users) };
    let delete = BulkDeleteInviteTargetUsersPayload { user_ids: Cow::Owned(users.to_vec()) };
    let expected = json!({"user_ids": ["41771983429993000"]});
    assert_eq!(serde_json::to_value(add)?, expected);
    assert_eq!(serde_json::to_value(delete)?, expected);
    Ok(())
}
