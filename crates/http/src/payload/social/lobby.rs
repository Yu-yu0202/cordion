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

//! Payloads for lobby endpoints.
//!
//! [`LobbyMemberPayload`] is a nested member entry for creating or modifying a
//! lobby. Send a bare array of [`BulkLobbyMemberPayload`] entries for a bulk
//! member update, or use [`UpsertLobbyMemberPayload`] when the user ID is part
//! of the endpoint path. Lobby metadata, dispatch-only message metadata, and
//! app-scoped message moderation metadata belong to different operations.

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::message::MessageFlags;
use cordion_model::social::lobby::{LobbyMemberFlags, Metadata};
use cordion_model::user::UserId;
use serde::Serialize;

use crate::patch::Patch;

/// The body of `POST /lobbies`.
///
/// See [Discord's create lobby endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#create-lobby
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateLobbyPayload<'a> {
    /// The lobby metadata to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Cow<'a, Metadata>>,

    /// The members to add to the lobby.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Cow<'a, [LobbyMemberPayload<'a>]>>,

    /// The seconds to wait before shutting down the lobby once it is idle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_timeout_seconds: Option<u64>,
}

/// The body of `PUT /lobbies`.
///
/// See [Discord's create or join lobby endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#create-or-join-lobby
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct CreateOrJoinLobbyPayload<'a> {
    /// The secret identifying the lobby.
    pub secret: Cow<'a, str>,

    /// The seconds to wait before shutting down the lobby once it is idle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_timeout_seconds: Option<u64>,

    /// The lobby metadata to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lobby_metadata: Option<Cow<'a, Metadata>>,

    /// The calling member's metadata to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member_metadata: Option<Cow<'a, Metadata>>,
}

/// The body of `PATCH /lobbies/{lobby.id}`.
///
/// See [Discord's modify lobby endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#modify-lobby
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct ModifyLobbyPayload<'a> {
    /// The lobby metadata to write.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Cow<'a, Metadata>>,

    /// The members to replace the lobby members with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub members: Option<Cow<'a, [LobbyMemberPayload<'a>]>>,

    /// The seconds to wait before shutting down the lobby once it is idle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_timeout_seconds: Option<u64>,
}

/// A member entry in a lobby request body.
///
/// [`additional_name`](Self::additional_name) is a [`Patch`]: `Patch::Unchanged`
/// omits the field and preserves the member's current value, `Patch::Null`
/// clears it, and `Patch::Set` sets it.
///
/// See [Discord's lobby member JSON params][params] for details.
///
/// [params]: https://docs.discord.com/developers/resources/lobby#lobby-member-json-params
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct LobbyMemberPayload<'a> {
    /// The user to add to the lobby.
    pub id: UserId,

    /// The member's metadata to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Cow<'a, Metadata>>,

    /// The member's lobby flags to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<LobbyMemberFlags>,

    /// The member's additional display name.
    ///
    /// When updating an existing member, `Patch::Unchanged` preserves the
    /// current value and `Patch::Null` clears it.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub additional_name: Patch<Cow<'a, str>>,
}

/// A member entry in the body of `POST /lobbies/{lobby.id}/members/bulk`.
///
/// [`additional_name`](Self::additional_name) is a [`Patch`]: `Patch::Unchanged`
/// omits the field and preserves the member's current value, `Patch::Null`
/// clears it, and `Patch::Set` sets it.
///
/// See [Discord's bulk update lobby members endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#bulk-update-lobby-members
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct BulkLobbyMemberPayload<'a> {
    /// The user to add, update, or remove.
    pub id: UserId,

    /// The member's metadata to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Cow<'a, Metadata>>,

    /// The member's lobby flags to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<LobbyMemberFlags>,

    /// The member's additional display name.
    ///
    /// `Patch::Unchanged` preserves the current value and `Patch::Null` clears
    /// it.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub additional_name: Patch<Cow<'a, str>>,

    /// Whether to remove the member instead of upserting them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_member: Option<bool>,
}

/// The body of `PUT /lobbies/{lobby.id}/members/{user.id}`.
///
/// [`additional_name`](Self::additional_name) is a [`Patch`]: `Patch::Unchanged`
/// omits the field and preserves the member's current value, `Patch::Null`
/// clears it, and `Patch::Set` sets it.
///
/// See [Discord's add a member to a lobby endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#add-a-member-to-a-lobby
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct UpsertLobbyMemberPayload<'a> {
    /// The member's metadata to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Cow<'a, Metadata>>,

    /// The member's lobby flags to set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<LobbyMemberFlags>,

    /// The member's additional display name.
    ///
    /// `Patch::Unchanged` preserves the current value and `Patch::Null` clears
    /// it.
    #[serde(default, skip_serializing_if = "Patch::is_unchanged")]
    pub additional_name: Patch<Cow<'a, str>>,
}

/// The body of `PATCH /lobbies/{lobby.id}/channel-linking`.
///
/// When [`channel_id`](Self::channel_id) is `None`, this payload serializes as
/// `{}`. Sending that JSON body unlinks the lobby.
///
/// See [Discord's link channel to lobby endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#link-channel-to-lobby
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct LinkLobbyChannelPayload {
    /// The channel to link, or `None` to unlink the lobby.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_id: Option<ChannelId>,
}

/// The body of `POST /lobbies/{lobby.id}/messages`.
///
/// See [Discord's send lobby message endpoint][endpoint] for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#send-lobby-message
#[derive(Clone, PartialEq, Eq, Serialize, Debug)]
#[cfg_attr(test, derive(serde::Deserialize))]
pub struct SendLobbyMessagePayload<'a> {
    /// The message content, which must be non-empty.
    pub content: Cow<'a, str>,

    /// Dispatch-only metadata delivered alongside the message.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Cow<'a, Metadata>>,

    /// The message flags to combine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flags: Option<MessageFlags>,
}

/// The body of `PUT /lobbies/{lobby.id}/messages/{message.id}/moderation-metadata`.
///
/// Discord documents this body as free-form key–value pairs rather than named
/// fields, so the whole body is the map: at most 5 keys, key length at most
/// 1024 characters, and value length at most 2000 characters.
///
/// See [Discord's update lobby message moderation metadata endpoint][endpoint]
/// for details.
///
/// [endpoint]: https://docs.discord.com/developers/resources/lobby#update-lobby-message-moderation-metadata
#[derive(Clone, PartialEq, Eq, Serialize, Debug, Default)]
#[cfg_attr(test, derive(serde::Deserialize))]
#[serde(transparent)]
pub struct UpdateLobbyMessageModerationMetadataPayload<'a> {
    /// The moderation metadata to store, keyed by its arbitrary keys.
    pub metadata: Cow<'a, Metadata>,
}
