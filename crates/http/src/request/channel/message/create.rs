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

//! Request for creating a message.

use std::borrow::Cow;

use cordion_model::channel::ChannelId;
use cordion_model::component::Component;
use cordion_model::message::{
    Embed, Message, MessageFlags, MessageNonce, MessageReference, SharedClientTheme,
};
use cordion_model::sticker::StickerId;

use crate::client::version::ApiVersion;
use crate::client::{HttpClient, MultipartRequest};
use crate::multipart::Attachment;
use crate::multipart::form::MultipartForm;
use crate::payload::message::CreateMessagePayload;
use crate::payload::message::mentions::AllowedMentions;
use crate::payload::message::poll::PollCreatePayload;
use crate::request::{Request, RequestFn};
use crate::route::route;

/// Request options for creating a message, including its attachments.
///
/// Use the builder methods on [`Request`] to set the message fields and
/// attachments.
#[derive(Debug, Default)]
pub struct CreateMessageOptions<'a> {
    body: CreateMessagePayload<'a>,
    attachments: Vec<Attachment<'a>>,
}

impl<V: ApiVersion> HttpClient<V> {
    /// Creates a message in a channel.
    ///
    /// The awaited request returns the created message. When attachments are
    /// present, the request uses `multipart/form-data`; otherwise the body is
    /// sent as JSON.
    ///
    /// With no options set, the builder sends `{}`. Discord requires at least
    /// one of `content`, `embeds`, `sticker_ids`, `components`, `poll`,
    /// `shared_client_theme`, or an attachment, except when
    /// `message_reference` makes the message a reply or a forward.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use cordion_http::client::{error::HttpError, HttpClient};
    /// use cordion_model::channel::ChannelId;
    ///
    /// # async fn example(client: &HttpClient, channel_id: ChannelId) -> Result<(), HttpError> {
    /// client
    ///     .create_message(channel_id)
    ///     .content("Hello, world!")
    ///     .await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`HttpError`](crate::client::error::HttpError) if the request fails.
    pub fn create_message(
        &self,
        channel_id: ChannelId,
    ) -> Request<CreateMessageOptions<'_>, impl RequestFn<CreateMessageOptions<'_>, Output = Message>>
    {
        Request::new(
            CreateMessageOptions::default(),
            async move |mut payload: CreateMessageOptions| {
                let route = route!(POST, "/channels/{channel_id}/messages", Channel(channel_id));

                if payload.attachments.is_empty() {
                    let request =
                        self.inner.create_request_with_builder::<V>(&route, |builder| {
                            builder.json(&payload.body)
                        })?;

                    return self.execute_json(route, request).await;
                }

                let mut form = MultipartForm::new();
                let mut metadata = Vec::with_capacity(payload.attachments.len());

                for (index, attachment) in payload.attachments.into_iter().enumerate() {
                    let (request, upload) = attachment.into_parts(index as u64);

                    metadata.push(request);
                    form = form.file(format!("files[{index}]"), upload);
                }

                payload.body.attachments = Some(Cow::Owned(metadata));

                let form = form.json(&payload.body)?;

                let request = MultipartRequest::new(form, |form| {
                    self.inner
                        .create_request_with_builder::<V>(&route, |builder| builder.multipart(form))
                });

                self.execute_json(route.clone(), request).await
            },
        )
    }
}

impl<'a, F> Request<CreateMessageOptions<'a>, F>
where
    F: RequestFn<CreateMessageOptions<'a>>,
{
    /// Sets the message's contents, up to 2000 characters.
    pub fn content(mut self, content: impl Into<Cow<'a, str>>) -> Self {
        self.payload.body.content = Some(content.into());
        self
    }

    /// Sets the message's nonce, up to 25 characters.
    pub fn nonce(mut self, nonce: MessageNonce) -> Self {
        self.payload.body.nonce = Some(nonce);
        self
    }

    /// Sets whether the message is a text-to-speech message.
    pub const fn tts(mut self, tts: bool) -> Self {
        self.payload.body.tts = Some(tts);
        self
    }

    /// Sets the message's `rich` embeds, up to ten.
    pub fn embeds(mut self, embeds: impl Into<Cow<'a, [Embed]>>) -> Self {
        self.payload.body.embeds = Some(embeds.into());
        self
    }

    /// Adds an embed to the message.
    pub fn embed(mut self, embed: Embed) -> Self {
        self.payload
            .body
            .embeds
            .get_or_insert_with(|| Cow::Owned(Vec::new()))
            .to_mut()
            .push(embed);

        self
    }

    /// Sets the message's mention restrictions.
    pub fn allowed_mentions(mut self, allowed: impl Into<Cow<'a, AllowedMentions<'a>>>) -> Self {
        self.payload.body.allowed_mentions = Some(allowed.into());
        self
    }

    /// Sets the reference that makes the message a reply or a forward.
    pub fn message_reference(mut self, reference: impl Into<Cow<'a, MessageReference>>) -> Self {
        self.payload.body.message_reference = Some(reference.into());
        self
    }

    /// Sets the message's components.
    pub fn components(mut self, components: impl Into<Cow<'a, [Component]>>) -> Self {
        self.payload.body.components = Some(components.into());
        self
    }

    /// Adds a component to the message.
    pub fn component(mut self, component: Component) -> Self {
        self.payload
            .body
            .components
            .get_or_insert_with(|| Cow::Owned(Vec::new()))
            .to_mut()
            .push(component);

        self
    }

    /// Sets the IDs of up to three guild stickers to send with the message.
    pub fn sticker_ids(mut self, sticker_ids: impl Into<Cow<'a, [StickerId]>>) -> Self {
        self.payload.body.sticker_ids = Some(sticker_ids.into());
        self
    }

    /// Adds a sticker ID to send with the message.
    pub fn sticker_id(mut self, sticker_id: StickerId) -> Self {
        self.payload
            .body
            .sticker_ids
            .get_or_insert_with(|| Cow::Owned(Vec::new()))
            .to_mut()
            .push(sticker_id);

        self
    }

    /// Sets the message's attachments.
    pub fn attachments(
        mut self,
        attachments: impl IntoIterator<Item = impl Into<Attachment<'a>>>,
    ) -> Self {
        self.payload.attachments = attachments.into_iter().map(Into::into).collect();
        self
    }

    /// Adds an attachment to the message.
    pub fn attachment(mut self, attachment: Attachment<'a>) -> Self {
        self.payload.attachments.push(attachment);
        self
    }

    /// Sets the message's flags.
    pub const fn flags(mut self, flags: MessageFlags) -> Self {
        self.payload.body.flags = Some(flags);
        self
    }

    /// Sets whether an existing message with the same author and
    /// [`nonce`](Self::nonce) should be returned instead of creating a new
    /// message.
    pub const fn enforce_nonce(mut self, enforce: bool) -> Self {
        self.payload.body.enforce_nonce = Some(enforce);
        self
    }

    /// Sets the poll to attach to the message.
    pub fn poll(mut self, poll: PollCreatePayload<'a>) -> Self {
        self.payload.body.poll = Some(poll);
        self
    }

    /// Sets the custom client-side theme to share with the message.
    pub fn shared_theme(mut self, theme: impl Into<Cow<'a, SharedClientTheme>>) -> Self {
        self.payload.body.shared_client_theme = Some(theme.into());
        self
    }
}
