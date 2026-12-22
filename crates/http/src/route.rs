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

//! Request paths and their rate-limit identities.
//!
//! A concrete HTTP path carries every path parameter. The rate-limit key
//! instead uses the method and path template, the authentication scope, and
//! the major resource for the endpoint. For example, individual message IDs
//! do not by themselves create separate buckets within a channel.

use std::borrow::Cow;
use std::fmt::Debug;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cordion_model::channel::ChannelId;
use cordion_model::guild::GuildId;
use cordion_model::message::MessageId;
use cordion_model::webhook::WebhookId;
use reqwest::Method;

macro_rules! route {
    (anonymous, $($route:tt)+) => {{
        let mut route = $crate::route::route!($($route)+);
        route.key.pattern.auth = $crate::route::AuthScope::Anonymous;
        route
    }};
    (@build $method:ident, $path:literal, $value:expr, $major:expr) => {
        $crate::route::Route {
            path: $value,
            key: $crate::route::RouteKey {
                pattern: $crate::route::RoutePattern {
                    method: ::reqwest::Method::$method,
                    template: $path,
                    partition: Default::default(),
                    auth: $crate::route::AuthScope::Bot,
                },
                major: $major,
            },
        }
    };
    ($method:ident, $path:literal $(,)?) => {
        $crate::route::route!(@build $method, $path, ::std::borrow::Cow::Borrowed($path), $crate::route::MajorParameter::None)
    };
    ($method:ident, $path:literal, None $(,)?) => {
        $crate::route::route!(@build $method, $path, ::std::borrow::Cow::Owned(format!($path)), $crate::route::MajorParameter::None)
    };
    ($method:ident, $path:literal, $major:ident($($arg:expr),+ $(,)?) $(,)?) => {
        $crate::route::route!(@build $method, $path, ::std::borrow::Cow::Owned(format!($path)), $crate::route::MajorParameter::$major($($arg),+))
    };
}

#[derive(Clone, Debug)]
pub(crate) struct Route {
    pub key: RouteKey,
    pub path: Cow<'static, str>,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct RouteKey {
    pub pattern: RoutePattern,
    pub major: MajorParameter,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub(crate) struct RoutePattern {
    pub auth: AuthScope,
    pub method: Method,
    pub template: &'static str,
    pub partition: RoutePartition,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum AuthScope {
    Bot,
    Anonymous,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub(crate) enum RoutePartition {
    #[default]
    Default = 0,
    DeleteOldMessage = 1,
}

#[derive(Clone, PartialEq, Eq, Hash)]
#[expect(
    dead_code,
    reason = "Top-level resources also used by routes beyond message deletion"
)]
pub(crate) enum MajorParameter {
    None,
    Channel(ChannelId),
    Guild(GuildId),
    Webhook(WebhookId),
    WebhookWithToken(WebhookId, Arc<str>),
}

impl Route {
    #[inline]
    pub(crate) const fn with_partition(mut self, partition: RoutePartition) -> Self {
        self.key.pattern.partition = partition;
        self
    }
}

// 14days
const OLD_MESSAGE_THRESHOLD: u64 = 14 * 24 * 60 * 60 * 1_000;

impl RoutePartition {
    pub(crate) fn delete_message(message_id: MessageId, now: SystemTime) -> Self {
        let created_at = message_id.timestamp();
        let threshold = UNIX_EPOCH + Duration::from_millis(created_at + OLD_MESSAGE_THRESHOLD);

        if now >= threshold {
            Self::DeleteOldMessage
        } else {
            Self::Default
        }
    }
}

impl Debug for MajorParameter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MajorParameter::None => write!(f, "None"),
            MajorParameter::Channel(id) => write!(f, "Channel({})", id),
            MajorParameter::Guild(id) => write!(f, "Guild({})", id),
            MajorParameter::Webhook(id) => write!(f, "Webhook({})", id),
            MajorParameter::WebhookWithToken(id, _) => {
                write!(f, "WebhookWithToken({id}, [redacted])")
            },
        }
    }
}

// Re-export of the macro
pub(crate) use route;
