use anyhow::Result;

use crate::Client;
#[derive(Clone, Debug)]
pub struct Events {
    pub client: Client,
}

impl Events {
    #[doc(hidden)]
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    #[doc = "Listen for project changes.\n\nStreams notifications for the authenticated user's \
             personal projects and active organization's projects.\n\nReturns text/event-stream. \
             Authenticate with session cookies or a bearer token.\n\nWait for `ready` before \
             loading project state with a GET. The stream sends it once its subscriptions are \
             active. Buffer events during the GET and repeat this sequence after reconnecting. \
             Notifications are best effort and may be duplicated or arrive out of order. Missed \
             events are not replayed; Last-Event-ID is ignored.\n\nNamed events carry an ApiEvent \
             JSON object. Supported events are project_changed, project_metadata_changed, \
             project_access_changed, and project_deleted. A null changes list requires a full \
             project manifest read. File IDs in project_changed belong to its immutable revision; \
             use that version's download endpoint to read the notified \
             bytes.\n\n```rust,no_run\nasync fn example_events_user() -> anyhow::Result<()> {\n    \
             let client = kittycad::Client::new_from_env();\n    let result: String = \
             client.events().user().await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn user<'a>(&'a self) -> Result<String, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "user/events"),
        );
        req = req.bearer_auth(&self.client.token);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await?;
            Ok(text)
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }
}
