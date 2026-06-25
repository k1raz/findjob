use crate::errors::SmtpError;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EmailMessage {
    pub to: String,
    pub subject: String,
    pub body: String,
    pub attachments: Vec<String>,
}

#[async_trait]
pub trait EmailSender: Send + Sync {
    async fn send(&self, message: EmailMessage) -> Result<(), SmtpError>;
}

pub struct EmailTemplate {
    pub subject: String,
    pub body_html: String,
    pub attachments: Vec<String>,
}

impl EmailTemplate {
    pub fn render(&self, params: &std::collections::HashMap<&str, &str>) -> EmailMessage {
        let mut body = self.body_html.clone();
        let mut subject = self.subject.clone();

        for (key, val) in params {
            let placeholder = format!("{{{{{}}}}}", key);
            body = body.replace(&placeholder, val);
            subject = subject.replace(&placeholder, val);
        }

        EmailMessage {
            to: String::new(),
            subject,
            body,
            attachments: self.attachments.clone(),
        }
    }
}
