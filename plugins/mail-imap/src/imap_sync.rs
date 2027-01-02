use sdkwork_communication_mail_service::{
    MailImapFetchedMessage, MailMailboxProbeResult, MailMailboxSyncParams, MailMailboxSyncResult,
    MailSyncError, MailSyncFuture, MailSyncPort,
};
use sdkwork_open_imap::{ImapClient, ImapConfig, ImapError};

use crate::config::ImapTransportConfig;

pub struct ImapMailSync {
    client: ImapClient,
}

impl ImapMailSync {
    pub fn new(config: ImapTransportConfig) -> Self {
        let client = ImapClient::new(ImapConfig {
            host: config.host,
            port: config.port,
            use_tls: config.use_tls,
            username: config.username,
            password: config.password,
            mailbox: config.mailbox,
        });
        Self { client }
    }

    pub async fn probe_mailbox(&self) -> Result<MailMailboxProbeResult, MailSyncError> {
        let mailbox = self.client.probe_mailbox().await.map_err(map_imap_error)?;
        Ok(MailMailboxProbeResult {
            mailbox: mailbox.mailbox,
            exists: mailbox.exists,
            uid_validity: mailbox.uid_validity,
            uid_next: mailbox.uid_next,
        })
    }

    pub async fn sync_mailbox(
        &self,
        params: MailMailboxSyncParams,
    ) -> Result<MailMailboxSyncResult, MailSyncError> {
        let result = self
            .client
            .sync_mailbox(params.mailbox.as_deref(), params.since_uid, params.limit)
            .await
            .map_err(map_imap_error)?;
        Ok(MailMailboxSyncResult {
            mailbox: result.mailbox,
            uid_validity: result.uid_validity,
            synced_count: result.synced_count,
            highest_uid: result.highest_uid,
            fetched: result
                .fetched
                .into_iter()
                .map(|message| MailImapFetchedMessage {
                    uid: message.uid,
                    subject: message.subject,
                    from_name: message.from_name,
                    from_email: message.from_email,
                    received_at: message.received_at,
                    message_id_header: message.message_id_header,
                })
                .collect(),
        })
    }

    async fn ping_imap(&self) -> Result<(), MailSyncError> {
        self.client.ping().await.map_err(map_imap_error)
    }
}

impl MailSyncPort for ImapMailSync {
    fn ping<'a>(&'a self) -> MailSyncFuture<'a> {
        Box::pin(async move { self.ping_imap().await })
    }

    fn probe_mailbox<'a>(
        &'a self,
    ) -> sdkwork_communication_mail_service::MailMailboxProbeFuture<'a> {
        Box::pin(async move { self.probe_mailbox().await })
    }

    fn sync_mailbox<'a>(
        &'a self,
        params: MailMailboxSyncParams,
    ) -> sdkwork_communication_mail_service::MailMailboxSyncFuture<'a> {
        Box::pin(async move { self.sync_mailbox(params).await })
    }
}

fn map_imap_error(error: ImapError) -> MailSyncError {
    match error {
        ImapError::Configuration(message) => MailSyncError::Configuration(message),
        ImapError::Sync(message) => MailSyncError::Sync(message),
    }
}
