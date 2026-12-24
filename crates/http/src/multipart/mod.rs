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

//! File inputs for request builders that support multipart uploads.
//!
//! An [`Upload`] carries a filename and file contents. Pass it to a setter
//! such as
//! [`target_user_ids_from_file`](crate::request::Request::target_user_ids_from_file).
//! The endpoint builder selects the form field and encodes any accompanying
//! JSON as `payload_json`. For message-style bodies, the
//! [`attachment`](crate::payload::message::attachment) module models the
//! metadata in that JSON separately from the actual file.
//!
//! [`Attachment`] pairs an [`Upload`] with optional message attachment
//! metadata. [`EditAttachment`] represents an existing attachment to retain or
//! a new [`Attachment`] to upload when editing a message.

pub(crate) mod attachment;
pub(crate) mod form;
pub(crate) mod reader;
pub(crate) mod upload;

pub use attachment::{Attachment, EditAttachment};
pub use upload::Upload;
