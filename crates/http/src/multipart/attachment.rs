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

use std::borrow::Cow;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use cordion_model::message::AttachmentId;

use crate::multipart::Upload;
use crate::payload::message::attachment::{AttachmentRequest, AttachmentRequestId};

/// An attachment to send with a message.
///
/// Wrap an [`Upload`] with [`Self::new`], then set optional metadata with the
/// builder methods. When attached to a message request, the file is uploaded
/// as a `files[n]` multipart part and its metadata is included in the
/// `attachments` array. Use [`EditAttachment`] when editing an existing
/// message.
#[derive(Debug)]
pub struct Attachment<'a> {
    upload: Upload,
    title: Option<Cow<'a, str>>,
    description: Option<Cow<'a, str>>,
    duration_secs: Option<f64>,
    waveform: Option<Cow<'a, str>>,
    is_spoiler: Option<bool>,
}

/// An attachment to keep or upload when editing a message.
///
/// Discord replaces a message's attachment list with the entries sent in an
/// edit request. Include an existing attachment as
/// [`Retain`](Self::Retain) to keep it, or a new file as
/// [`Upload`](Self::Upload) to upload it.
#[derive(Debug)]
pub enum EditAttachment<'a> {
    /// An existing attachment to keep, with optional metadata updates.
    Retain {
        /// The ID of the existing attachment.
        id: AttachmentId,
        /// A new description for the attachment, or `None` to leave it
        /// unchanged.
        description: Option<Cow<'a, str>>,
        /// A new spoiler state for the attachment, or `None` to leave it
        /// unchanged.
        is_spoiler: Option<bool>,
    },

    /// A new attachment to upload.
    Upload(Attachment<'a>),
}

impl<'a> From<AttachmentId> for EditAttachment<'a> {
    fn from(id: AttachmentId) -> Self {
        Self::Retain { id, description: None, is_spoiler: None }
    }
}

impl<'a> From<Attachment<'a>> for EditAttachment<'a> {
    fn from(attachment: Attachment<'a>) -> Self {
        Self::Upload(attachment)
    }
}

impl<'a> Attachment<'a> {
    /// Creates an attachment from an [`Upload`].
    pub const fn new(upload: Upload) -> Self {
        Self {
            upload,
            title: None,
            description: None,
            duration_secs: None,
            waveform: None,
            is_spoiler: None,
        }
    }

    /// Sets the attachment's title.
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the attachment's description or alt text.
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets whether the attachment is marked as a spoiler.
    pub const fn spoiler(mut self, spoiler: bool) -> Self {
        self.is_spoiler = Some(spoiler);
        self
    }

    /// Sets the duration of the attached audio or video, required for voice
    /// messages.
    pub const fn duration(mut self, duration: Duration) -> Self {
        self.duration_secs = Some(duration.as_secs_f64());
        self
    }

    /// Sets the sampled waveform of the attached audio, required for voice
    /// messages.
    ///
    /// Each byte in `samples` is one datapoint of the waveform. The samples
    /// are base64-encoded for Discord.
    pub fn waveform(mut self, samples: impl AsRef<[u8]>) -> Self {
        self.waveform = Some(Cow::Owned(STANDARD.encode(samples)));
        self
    }

    /// Splits the attachment into metadata for the `attachments` array and its
    /// file upload.
    pub(crate) fn into_parts(self, index: u64) -> (AttachmentRequest<'a>, Upload) {
        let metadata = AttachmentRequest {
            id: AttachmentRequestId::Index(index),
            filename: None,
            title: self.title,
            description: self.description,
            duration_secs: self.duration_secs,
            waveform: self.waveform,
            is_spoiler: self.is_spoiler,
        };

        (metadata, self.upload)
    }
}

impl<'a> From<Upload> for Attachment<'a> {
    fn from(upload: Upload) -> Self {
        Self::new(upload)
    }
}
