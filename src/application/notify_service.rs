use crate::domain::notifications::EmailSender;
use crate::domain::profile::ProfileRepository;
use crate::domain::vacancy::Vacancy;
use crate::errors::AppError;
use crate::infrastructure::email::smtp_client::SmtpEmailSender;
use crate::infrastructure::email::templates::job_template_en::job_application_en_template;
use std::collections::HashMap;
use std::sync::Arc;

pub struct NotifyService {
    profile_repo: Arc<dyn ProfileRepository>,
}

impl NotifyService {
    pub fn new(profile_repo: Arc<dyn ProfileRepository>) -> Self {
        Self { profile_repo }
    }

    pub async fn notify_employer(&self, vacancy: &Vacancy) -> Result<(), AppError> {
        let profile = match self.profile_repo.get_first().await? {
            Some(p) => p,
            None => {
                log::warn!("No user profile found. Cannot send notifications.");
                return Ok(());
            }
        };

        let recipient = match &vacancy.apply_email {
            Some(email) => email.clone(),
            None => {
                log::warn!(
                    "No email address found for vacancy: {} at {}",
                    vacancy.title,
                    vacancy.company
                );
                return Ok(());
            }
        };

        let sender = SmtpEmailSender::new(
            &profile.smtp_host,
            profile.smtp_port,
            &profile.smtp_user,
            &profile.smtp_pass,
            &profile.smtp_from,
        )
        .map_err(AppError::Smtp)?;

        let template = job_application_en_template();

        let mut params = HashMap::new();
        params.insert("vacancy_title", vacancy.title.as_str());
        params.insert("my_name", profile.my_name.as_str());
        params.insert("my_linkedin", profile.my_linkedin.as_str());

        let mut email_message = template.render(&params);
        email_message.to = recipient.clone();

        sender.send(email_message).await?;

        log::info!(
            "Notification sent to {} for vacancy: {}",
            recipient,
            vacancy.title
        );

        Ok(())
    }
}
