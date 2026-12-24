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

//! Close codes Discord sends when it closes a Gateway connection.

use serde::{Deserialize, Serialize};

/// The reason Discord closed a Gateway connection.
///
/// The codes are documented as an open set in practice, so unrecognized values
/// are preserved instead of rejected. Use [`should_reconnect`](Self::should_reconnect)
/// to decide whether reconnecting can succeed, or [`is_resumable`](Self::is_resumable)
/// to ask whether the session can be resumed. Both return `None` for a code
/// Discord does not document.
///
/// See [Discord's Gateway close event codes][codes] for details.
///
/// [codes]: https://docs.discord.com/developers/topics/opcodes-and-status-codes#gateway-gateway-close-event-codes
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(transparent)]
pub struct GatewayCloseCode(u16);

impl GatewayCloseCode {
    /// Something went wrong unexpectedly; Discord is unsure what.
    pub const UNKNOWN_ERROR: Self = Self(4000);

    /// An invalid Gateway opcode or an invalid payload for an opcode was sent.
    pub const UNKNOWN_OPCODE: Self = Self(4001);

    /// An invalid payload was sent to Discord.
    pub const DECODE_ERROR: Self = Self(4002);

    /// A payload was sent before identifying, or the session was invalidated.
    pub const NOT_AUTHENTICATED: Self = Self(4003);

    /// The account token sent when identifying is incorrect.
    pub const AUTHENTICATION_FAILED: Self = Self(4004);

    /// More than one identify payload was sent.
    pub const ALREADY_AUTHENTICATED: Self = Self(4005);

    /// The sequence number sent when resuming was invalid.
    pub const INVALID_SEQ: Self = Self(4007);

    /// Payloads are being sent too quickly.
    pub const RATE_LIMITED: Self = Self(4008);

    /// The session timed out.
    pub const SESSION_TIMED_OUT: Self = Self(4009);

    /// An invalid shard was sent when identifying.
    pub const INVALID_SHARD: Self = Self(4010);

    /// The session would handle too many guilds, so sharding is required.
    pub const SHARDING_REQUIRED: Self = Self(4011);

    /// An invalid API version was sent for the Gateway.
    pub const INVALID_API_VERSION: Self = Self(4012);

    /// An invalid Gateway intent was sent when identifying.
    pub const INVALID_INTENTS: Self = Self(4013);

    /// A disallowed Gateway intent was sent when identifying.
    pub const DISALLOWED_INTENTS: Self = Self(4014);

    /// Returns the close code exactly as Discord sent it.
    #[inline]
    #[must_use]
    pub const fn raw(self) -> u16 {
        self.0
    }

    /// Returns whether reconnecting after this close code can succeed.
    ///
    /// `Some(false)` means reconnecting will keep failing until the application
    /// is fixed, such as an invalid token or a missing privileged intent.
    /// `None` means Discord does not document the code.
    #[must_use]
    pub const fn should_reconnect(self) -> Option<bool> {
        match self.0 {
            4000 | 4001 | 4002 | 4003 | 4005 | 4007 | 4008 | 4009 => Some(true),
            4004 | 4010 | 4011 | 4012 | 4013 | 4014 => Some(false),
            _ => None,
        }
    }

    /// Returns whether the session can be resumed after this close code.
    ///
    /// Only [`SESSION_TIMED_OUT`](Self::SESSION_TIMED_OUT) documents a session
    /// that is already gone, so every other documented code keeps the session
    /// resumable. `None` means Discord does not document the code.
    #[must_use]
    pub const fn is_resumable(self) -> Option<bool> {
        match self.0 {
            4009 => Some(false),
            4000 | 4001 | 4002 | 4003 | 4004 | 4005 | 4007 | 4008 | 4010 | 4011 | 4012 | 4013
            | 4014 => Some(true),
            _ => None,
        }
    }
}

impl From<u16> for GatewayCloseCode {
    #[inline]
    fn from(raw: u16) -> Self {
        Self(raw)
    }
}
