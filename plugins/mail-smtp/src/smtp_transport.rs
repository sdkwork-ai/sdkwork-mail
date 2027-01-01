use sdkwork_communication_mail_service::{
    MailOutboundMessage, MailTransportError, MailTransportFuture, MailTransportPort,
};

use crate::config::SmtpTransportConfig;
use crate::validate_outbound_message;

#[derive(Clone)]
pub struct SmtpMailTransport {
    client: sdkwork_open_smtp::SmtpClient,
}

impl SmtpMailTransport {
    pub fn new(config: SmtpTransportConfig) -> Self {
        let client = sdkwork_open_smtp::SmtpClient::new(sdkwork_open_smtp::SmtpConfig {
            host: config.host.clone(),
            port: config.port,
            use_tls: config.use_tls,
            implicit_tls: false,
            username: config.username.clone(),
            password: config.password.clone(),
            from_email: config.from_email.clone(),
            max_send_retries: config.max_send_retries,
        });
        let _ = &config;
        Self { client }
    }

    fn to_email_message(message: &MailOutboundMessage) -> sdkwork_open_messaging::EmailMessage {
        sdkwork_open_messaging::EmailMessage {
            from: message.from_email.clone(),
            to: vec![message.to_email.clone()],
            subject: message.subject.clone(),
            text: message.body_text.clone(),
            html: message.body_html.clone(),
            ..sdkwork_open_messaging::EmailMessage::default()
        }
    }

    async fn send_inner(&self, message: &MailOutboundMessage) -> Result<(), MailTransportError> {
        validate_outbound_message(message)?;
        self.client
            .send_email_message(&Self::to_email_message(message))
            .await
            .map(|_| ())
            .map_err(|error| MailTransportError::Delivery(error.to_string()))
    }

    pub async fn verify_connection(&self) -> Result<(), MailTransportError> {
        self.client
            .verify_connection()
            .await
            .map_err(|error| MailTransportError::Delivery(error.to_string()))
    }
}

impl MailTransportPort for SmtpMailTransport {
    fn send<'a>(&'a self, message: &'a MailOutboundMessage) -> MailTransportFuture<'a> {
        let transport = self.clone();
        let outbound = message.clone();
        Box::pin(async move { transport.send_inner(&outbound).await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_plaintext_message() {
        let message = MailOutboundMessage {
            from_email: "noreply@example.com".to_owned(),
            to_email: "user@example.com".to_owned(),
            subject: "Hello".to_owned(),
            body_text: Some("plain body".to_owned()),
            body_html: None,
        };
        validate_outbound_message(&message).expect("message should validate");
        let translated = SmtpMailTransport::to_email_message(&message);
        assert_eq!(translated.to, vec!["user@example.com".to_owned()]);
    }
}
