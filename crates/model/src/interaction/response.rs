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

//! The callback an application sends back for an interaction.
//!
//! See [Discord's receiving and responding documentation][reference] for details.
//!
//! [reference]: https://docs.discord.com/developers/interactions/receiving-and-responding

use serde::{Deserialize, Serialize};

/// The type of an interaction callback, also returned in the callback response.
///
/// Unrecognized values are preserved. See [Discord's interaction callback
/// types][types] for details.
///
/// [types]: https://docs.discord.com/developers/interactions/receiving-and-responding#interaction-response-object-interaction-callback-type
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(transparent)]
pub struct InteractionCallbackType(u8);

impl InteractionCallbackType {
    /// Acknowledges a PING.
    pub const PONG: Self = Self(1);

    /// Responds with a message.
    pub const CHANNEL_MESSAGE_WITH_SOURCE: Self = Self(4);

    /// Acknowledges the interaction and shows a loading state until the
    /// response is edited.
    pub const DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE: Self = Self(5);

    /// Acknowledges a component interaction and edits the original message
    /// later without a loading state.
    pub const DEFERRED_UPDATE_MESSAGE: Self = Self(6);

    /// Edits the message the component was attached to.
    pub const UPDATE_MESSAGE: Self = Self(7);

    /// Responds to an autocomplete interaction with choices.
    pub const APPLICATION_COMMAND_AUTOCOMPLETE_RESULT: Self = Self(8);

    /// Responds with a modal.
    pub const MODAL: Self = Self(9);

    /// Responds with an upgrade button.
    ///
    /// Deprecated by Discord.
    pub const PREMIUM_REQUIRED: Self = Self(10);

    /// Launches the Activity associated with the application.
    pub const LAUNCH_ACTIVITY: Self = Self(12);

    /// Returns the raw integer value Discord sent.
    #[inline]
    #[must_use]
    pub const fn raw(self) -> u8 {
        self.0
    }
}
