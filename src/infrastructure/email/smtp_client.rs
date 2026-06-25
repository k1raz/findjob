use async_trait::async_trait;
use lettre::message::{Attachment, MultiPart, SinglePart, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use std::fs;

use crate::domain::notifications::{EmailMessage, EmailSender};
use crate::errors::SmtpError;

pub struct SmtpEmailSender {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from_email: String,
}

impl SmtpEmailSender {
    pub fn new(
        host: &str,
        port: u16,
        user: &str,
        pass: &str,
        from: &str,
    ) -> Result<Self, SmtpError> {
        let creds = Credentials::new(user.to_string(), pass.to_string());

        let transport = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)
            .map_err(|e| SmtpError::SendFailed(e.to_string()))?
            .port(port)
            .credentials(creds)
            .build();

        Ok(Self {
            transport,
            from_email: from.to_string(),
        })
    }
}

#[async_trait]
impl EmailSender for SmtpEmailSender {
    async fn send(&self, message: EmailMessage) -> Result<(), SmtpError> {
        let mut multipart = MultiPart::mixed().singlepart(SinglePart::html(message.body));

        for path in message.attachments {
            let file_content = fs::read(&path).map_err(|e| {
                SmtpError::BuildFailed(format!("Failed to read attachment {}: {}", path, e))
            })?;

            let filename = path.split('/').last().unwrap_or("attachment");

            let attachment = Attachment::new(filename.to_string()).body(
                file_content,
                ContentType::parse("application/pdf")
                    .map_err(|e| SmtpError::BuildFailed(e.to_string()))?,
            );
            multipart = multipart.singlepart(attachment);
        }

        let email = Message::builder()
            .from(
                self.from_email
                    .parse()
                    .map_err(|e: lettre::address::AddressError| {
                        SmtpError::BuildFailed(e.to_string())
                    })?,
            )
            .to(message
                .to
                .parse()
                .map_err(|e: lettre::address::AddressError| {
                    SmtpError::BuildFailed(e.to_string())
                })?)
            .subject(message.subject)
            .multipart(multipart)
            .map_err(|e| SmtpError::BuildFailed(e.to_string()))?;

        self.transport
            .send(email)
            .await
            .map_err(|e| SmtpError::SendFailed(e.to_string()))?;

        Ok(())
    }
}
