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

//! Requests for channel and channel-related operations.
//!
//! The client supports fetching, modifying, or deleting a channel, following
//! an announcement channel, changing a voice channel's status, triggering
//! typing, creating, editing, fetching, deleting, and crossposting messages,
//! adding and removing reactions, pinning and unpinning messages, listing
//! channel pins, ending polls, retrieving poll votes, and working with
//! invites and permission overwrites. Body types for channel creation and
//! modification are in [`crate::payload::channel::modify`]; thread creation
//! bodies are in [`crate::payload::channel::thread`]. Message bodies are in
//! [`crate::payload::message`].

pub mod delete;
pub mod follow;
pub mod get;
pub mod invite;
pub mod message;
pub mod modify;
pub mod permission;
pub mod typing;
pub mod voice_status;
