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

//! Requests for channel permission operations.
//!
//! A permission overwrite modifies a single role's or member's permissions in
//! a channel. It is separate from the guild permissions granted by a role.
//! [`PermissionTarget`] identifies the overwrite's subject.

use cordion_model::channel::{OverwriteId, OverwriteType};
use cordion_model::role::RoleId;
use cordion_model::user::UserId;

pub mod delete;
pub mod edit;

/// Represents the target of a permission overwrite.
#[derive(Clone, Copy, Debug)]
pub enum PermissionTarget {
    /// An overwrite for a role.
    Role(RoleId),
    /// An overwrite for a guild member, identified by user ID.
    Member(UserId),
}

impl PermissionTarget {
    pub(crate) const fn into_parts(self) -> (OverwriteId, OverwriteType) {
        match self {
            Self::Role(id) => (id.cast(), OverwriteType::ROLE),
            Self::Member(id) => (id.cast(), OverwriteType::MEMBER),
        }
    }
}
