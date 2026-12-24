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

//! Request for editing a message.

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::component::Component;
use cordion_model::message::{Embed, Message, MessageFlags, MessageId};

use crate::client::version::ApiVersion;
use crate::client::{HttpClient, MultipartRequest};
use crate::multipart::EditAttachment;
use crate::multipart::form::MultipartForm;
use crate::patch::Patch;
use crate::payload::message::EditMessagePayload;
use crate::payload::message::attachment::{AttachmentRequest, AttachmentRequestId};
use crate::payload::message::mentions::AllowedMentions;
use crate::request::{Request, RequestFn};
use crate::route::route;

/// Request options for editing a message, including its attachments.
///
/// Use the builder methods on [`Request`] to set the message fields and the
/// attachments to retain or upload.
#[derive(Debug, Default)]
pub struct EditMessageOptions<'a> {
    body: EditMessagePayload<'a>,
    attachments: Option<Vec<EditAttachment<'a>>>,
}

impl<V: ApiVersion> HttpClient<V> {
    /// Edits a message in a channel.
    ///
    /// The awaited request returns the edited message. When the attachment
    /// list includes an [`EditAttachment::Upload`], the request uses
    /// `multipart/form-data`; otherwise the body is sent as JSON.
    ///
    /// Use [`Request::attachments`] to replace the message's attachments or
    /// [`Request::clear_attachments`] to remove all of them. Fields not set on
    /// the builder are omitted from the request.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::{channel::ChannelId, message::MessageId};
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId, message_id: MessageId) -> Result<(), HttpError> {
    /// client
    ///     .edit_message(channel_id, message_id)
    ///     .content("Edited message content")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn edit_message(
        &self,
        channel_id: ChannelId,
        message_id: MessageId,
    ) -> Request<EditMessageOptions<'_>, impl RequestFn<EditMessageOptions<'_>, Output = Message>>
    {
        Request::new(EditMessageOptions::default(), async move |mut payload: EditMessageOptions| {
            let route =
                route!(PATCH, "/channels/{channel_id}/messages/{message_id}", Channel(channel_id));

            let mut form = MultipartForm::new();
            let mut upload_index = 0_u64;

            if let Some(attachments) = payload.attachments {
                let mut metadata = Vec::with_capacity(attachments.len());

                for attachment in attachments {
                    match attachment {
                        EditAttachment::Retain { id, description, is_spoiler } => {
                            metadata.push(AttachmentRequest {
                                id: AttachmentRequestId::Snowflake(id),
                                filename: None,
                                title: None,
                                description,
                                duration_secs: None,
                                waveform: None,
                                is_spoiler,
                            });
                        },

                        EditAttachment::Upload(attachment) => {
                            let (request, upload) = attachment.into_parts(upload_index);

                            metadata.push(request);
                            form = form.file(format!("files[{upload_index}]"), upload);

                            upload_index += 1;
                        },
                    }
                }

                payload.body.attachments = Patch::Set(Cow::Owned(metadata));
            }

            if upload_index == 0 {
                let request = self.inner.create_request_with_builder::<V>(&route, |builder| {
                    builder.json(&payload.body)
                })?;

                return self.execute_json(route, request).await;
            }

            let form = form.json(&payload.body)?;

            let request = MultipartRequest::new(form, |form| {
                self.inner
                    .create_request_with_builder::<V>(&route, |builder| builder.multipart(form))
            });

            self.execute_json(route.clone(), request).await
        })
    }
}

impl<'a, F> Request<EditMessageOptions<'a>, F>
where
    F: RequestFn<EditMessageOptions<'a>>,
{
    /// Sets the message's contents, up to 2000 characters.
    pub fn content(mut self, content: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.content = Patch::Set(content.into());
        self
    }

    /// Clears the message's content by sending `null`.
    pub fn clear_content(mut self) -> Self {
        self.payload.body.content = Patch::Null;
        self
    }

    /// Sets the message's `rich` embeds, up to ten.
    pub fn embeds(mut self, embeds: impl Into<Cow<'a, [Embed]>>) -> Self {
        self.payload.body.embeds = Patch::Set(embeds.into());
        self
    }

    /// Clears the message's embeds by sending `null`.
    pub fn clear_embeds(mut self) -> Self {
        self.payload.body.embeds = Patch::Null;
        self
    }

    /// Sets the message's flags.
    pub const fn flags(mut self, flags: MessageFlags) -> Self {
        self.payload.body.flags = Patch::Set(flags);
        self
    }

    /// Clears the message's flags by sending `null`.
    pub const fn clear_flags(mut self) -> Self {
        self.payload.body.flags = Patch::Null;
        self
    }

    /// Sets the message's mention restrictions.
    pub fn allowed_mentions(
        mut self,
        allowed_mentions: impl Into<Cow<'a, AllowedMentions<'a>>>,
    ) -> Self {
        self.payload.body.allowed_mentions = Patch::Set(allowed_mentions.into());
        self
    }

    /// Clears the message's mention restrictions by sending `null`.
    pub fn clear_allowed_mentions(mut self) -> Self {
        self.payload.body.allowed_mentions = Patch::Null;
        self
    }

    /// Sets the message's components.
    pub fn components(mut self, components: impl Into<Cow<'a, [Component]>>) -> Self {
        self.payload.body.components = Patch::Set(components.into());
        self
    }

    /// Clears the message's components by sending `null`.
    pub fn clear_components(mut self) -> Self {
        self.payload.body.components = Patch::Null;
        self
    }

    /// Replaces the message's attachments.
    ///
    /// Existing attachments not included in the list are removed. Use
    /// [`EditAttachment::Retain`] for existing attachments to keep and
    /// [`EditAttachment::Upload`] for new files. Including a new upload sends
    /// the request as `multipart/form-data`.
    pub fn attachments(
        mut self,
        attachments: impl IntoIterator<Item = EditAttachment<'a>>,
    ) -> Self {
        self.payload.attachments = Some(attachments.into_iter().collect());

        self
    }

    /// Clears the message's attachments by sending an empty array.
    pub fn clear_attachments(mut self) -> Self {
        self.payload.attachments = Some(Vec::new());
        self
    }
}
