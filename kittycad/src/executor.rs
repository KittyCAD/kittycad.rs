use anyhow::Result;

use crate::Client;
#[derive(Clone, Debug, Default)]
pub struct ListExecutionJobsParams {
    pub created_after: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: Option<u32>,
    pub page_token: Option<String>,
    pub runtime_id: Option<String>,
    pub sort_by: Option<crate::types::CreatedAtSortMode>,
    pub status: Option<crate::types::ExecutionJobStatus>,
}

#[derive(Clone, Debug)]
pub struct Executor {
    pub client: Client,
}

impl Executor {
    #[doc(hidden)]
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    #[doc = "Upload one input as binary data or multiple named files as multipart form data.\n\n```rust,no_run\nasync fn example_executor_upload_execution_input() -> anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let result: kittycad::types::ExecutionInputUploadResponse = client\n        .executor()\n        .upload_execution_input(&bytes::Bytes::from(\"some-string\"))\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn upload_execution_input<'a>(
        &'a self,
        body: &bytes::Bytes,
    ) -> Result<crate::types::ExecutionInputUploadResponse, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!("{}/{}", self.client.base_url, "execution/inputs"),
        );
        req = req.bearer_auth(&self.client.token);
        req = req.body(body.clone());
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "List execution jobs owned by the active user or organization.\n\n**Parameters:**\n\n- `created_after: Option<chrono::DateTime<chrono::Utc>>`: Return only jobs created after this timestamp.\n- `limit: Option<u32>`: Maximum number of items returned by a single call\n- `page_token: Option<String>`: Token returned by previous call to retrieve the subsequent page\n- `runtime_id: Option<String>`: Return only jobs using this runtime.\n- `sort_by: Option<crate::types::CreatedAtSortMode>`\n- `status: Option<crate::types::ExecutionJobStatus>`: Return only jobs in this lifecycle state.\n\n```rust,no_run\nuse futures_util::TryStreamExt;\nasync fn example_executor_list_execution_jobs_stream() -> anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let mut executor = client.executor();\n    let mut stream =\n        executor.list_execution_jobs_stream(kittycad::executor::ListExecutionJobsParams {\n            created_after: Some(chrono::Utc::now()),\n            limit: Some(4 as u32),\n            page_token: Some(\"some-string\".to_string()),\n            runtime_id: Some(\"some-string\".to_string()),\n            sort_by: Some(kittycad::types::CreatedAtSortMode::CreatedAtDescending),\n            status: Some(kittycad::types::ExecutionJobStatus::Canceled),\n        });\n    loop {\n        match stream.try_next().await {\n            Ok(Some(item)) => {\n                println!(\"{:?}\", item);\n            }\n            Ok(None) => {\n                break;\n            }\n            Err(err) => {\n                return Err(err.into());\n            }\n        }\n    }\n\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn list_execution_jobs<'a>(
        &'a self,
        params: ListExecutionJobsParams,
    ) -> Result<crate::types::ExecutionJobResponseResultsPage, crate::types::error::Error> {
        let ListExecutionJobsParams {
            created_after,
            limit,
            page_token,
            runtime_id,
            sort_by,
            status,
        } = params;
        let mut req = self.client.client.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "execution/jobs"),
        );
        req = req.bearer_auth(&self.client.token);
        let mut query_params = vec![];
        if let Some(p) = created_after {
            query_params.push(("created_after", format!("{}", p)));
        }

        if let Some(p) = limit {
            query_params.push(("limit", format!("{}", p)));
        }

        if let Some(p) = page_token {
            query_params.push(("page_token", p));
        }

        if let Some(p) = runtime_id {
            query_params.push(("runtime_id", p));
        }

        if let Some(p) = sort_by {
            query_params.push(("sort_by", format!("{}", p)));
        }

        if let Some(p) = status {
            query_params.push(("status", format!("{}", p)));
        }

        req = req.query(&query_params);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "List execution jobs owned by the active user or organization.\n\n**Parameters:**\n\n- `created_after: Option<chrono::DateTime<chrono::Utc>>`: Return only jobs created after this timestamp.\n- `limit: Option<u32>`: Maximum number of items returned by a single call\n- `page_token: Option<String>`: Token returned by previous call to retrieve the subsequent page\n- `runtime_id: Option<String>`: Return only jobs using this runtime.\n- `sort_by: Option<crate::types::CreatedAtSortMode>`\n- `status: Option<crate::types::ExecutionJobStatus>`: Return only jobs in this lifecycle state.\n\n```rust,no_run\nuse futures_util::TryStreamExt;\nasync fn example_executor_list_execution_jobs_stream() -> anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let mut executor = client.executor();\n    let mut stream =\n        executor.list_execution_jobs_stream(kittycad::executor::ListExecutionJobsParams {\n            created_after: Some(chrono::Utc::now()),\n            limit: Some(4 as u32),\n            page_token: Some(\"some-string\".to_string()),\n            runtime_id: Some(\"some-string\".to_string()),\n            sort_by: Some(kittycad::types::CreatedAtSortMode::CreatedAtDescending),\n            status: Some(kittycad::types::ExecutionJobStatus::Canceled),\n        });\n    loop {\n        match stream.try_next().await {\n            Ok(Some(item)) => {\n                println!(\"{:?}\", item);\n            }\n            Ok(None) => {\n                break;\n            }\n            Err(err) => {\n                return Err(err.into());\n            }\n        }\n    }\n\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    #[cfg(not(feature = "js"))]
    pub fn list_execution_jobs_stream<'a>(
        &'a self,
        params: ListExecutionJobsParams,
    ) -> impl futures::Stream<
        Item = Result<crate::types::ExecutionJobResponse, crate::types::error::Error>,
    > + Unpin
           + '_ {
        use futures::{StreamExt, TryFutureExt, TryStreamExt};

        use crate::types::paginate::Pagination;
        let mut params = params;
        params.page_token = std::default::Default::default();
        let params_for_call = params.clone();
        let ListExecutionJobsParams {
            created_after,
            limit,
            runtime_id,
            sort_by,
            status,
            ..
        } = params;
        let pagination_url_path = ("execution/jobs").to_string();
        let mut pagination_query_params: Vec<(&str, String)> = Vec::new();
        if let Some(p) = created_after.as_ref() {
            pagination_query_params.push(("created_after", format!("{}", p)));
        }

        if let Some(p) = limit.as_ref() {
            pagination_query_params.push(("limit", format!("{}", p)));
        }

        if let Some(p) = runtime_id.as_ref() {
            pagination_query_params.push(("runtime_id", p.clone()));
        }

        if let Some(p) = sort_by.as_ref() {
            pagination_query_params.push(("sort_by", format!("{}", p)));
        }

        if let Some(p) = status.as_ref() {
            pagination_query_params.push(("status", format!("{}", p)));
        }

        let stream = self
            .list_execution_jobs(params_for_call)
            .map_ok(move |result| {
                let items = futures::stream::iter(result.items().into_iter().map(Ok));
                let next_pages = futures::stream::try_unfold(
                    (None, result),
                    move |(prev_page_token, new_result)| {
                        let pagination_url_path = pagination_url_path.clone();
                        let pagination_query_params = pagination_query_params.clone();
                        async move {
                            if new_result.has_more_pages()
                                && !new_result.items().is_empty()
                                && prev_page_token != new_result.next_page_token()
                            {
                                async {
                                    let mut req = self.client.client.request(
                                        http::Method::GET,
                                        format!(
                                            "{}/{}",
                                            self.client.base_url,
                                            pagination_url_path.clone()
                                        ),
                                    );
                                    req = req.bearer_auth(&self.client.token);
                                    let query_params = pagination_query_params.clone();
                                    req = req.query(&query_params);
                                    let mut request = req.build()?;
                                    request =
                                        new_result.next_page_with_param(request, "page_token")?;
                                    let resp = self.client.client.execute(request).await?;
                                    let status = resp.status();
                                    if status.is_success() {
                                        let text = resp.text().await.unwrap_or_default();
                                        serde_json::from_str(&text).map_err(|err| {
                                            crate::types::error::Error::from_serde_error(
                                                crate::types::error::SerdeError::new(
                                                    text.to_string(),
                                                    err,
                                                ),
                                                status,
                                            )
                                        })
                                    } else {
                                        let text = resp.text().await.unwrap_or_default();
                                        Err(crate::types::error::Error::Server {
                                            body: text.to_string(),
                                            status,
                                        })
                                    }
                                }
                                .map_ok(|result: crate::types::ExecutionJobResponseResultsPage| {
                                    Some((
                                        futures::stream::iter(result.items().into_iter().map(Ok)),
                                        (new_result.next_page_token(), result),
                                    ))
                                })
                                .await
                            } else {
                                Ok(None)
                            }
                        }
                    },
                )
                .try_flatten();
                items.chain(next_pages)
            })
            .try_flatten_stream();
        #[cfg(target_arch = "wasm32")]
        {
            stream.boxed_local()
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            stream.boxed()
        }
    }

    #[doc = "Submit an execution job.\n\nRequires the execution_jobs feature for the active user or organization. Retry a submission with the same Idempotency-Key and request body to recover the original job.\n\n```rust,no_run\nuse std::str::FromStr;\nasync fn example_executor_create_execution_job() -> anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let result: kittycad::types::ExecutionJobResponse = client\n        .executor()\n        .create_execution_job(&kittycad::types::ExecutionJobCreateRequest {\n            command: vec![\"some-string\".to_string()],\n            compute_profile_id: \"some-string\".to_string(),\n            environment: Some(std::collections::HashMap::from([(\n                \"some-key\".to_string(),\n                \"some-string\".to_string(),\n            )])),\n            inputs: vec![kittycad::types::ExecutionJobInput {\n                artifact_id: uuid::Uuid::from_str(\"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\")?,\n                path: \"some-string\".to_string(),\n            }],\n            outputs: vec![kittycad::types::ExecutionJobOutput {\n                path: \"some-string\".to_string(),\n                required: true,\n            }],\n            runtime_id: \"some-string\".to_string(),\n            timeout_seconds: 4 as i64,\n        })\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn create_execution_job<'a>(
        &'a self,
        body: &crate::types::ExecutionJobCreateRequest,
    ) -> Result<crate::types::ExecutionJobResponse, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!("{}/{}", self.client.base_url, "execution/jobs"),
        );
        req = req.bearer_auth(&self.client.token);
        req = req.json(body);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Get one execution job owned by the active user or \
             organization.\n\n**Parameters:**\n\n- `id: uuid::Uuid`: The identifier. \
             (required)\n\n```rust,no_run\nuse std::str::FromStr;\nasync fn \
             example_executor_get_execution_job() -> anyhow::Result<()> {\n    let client = \
             kittycad::Client::new_from_env();\n    let result: \
             kittycad::types::ExecutionJobResponse = client\n        .executor()\n        \
             .get_execution_job(uuid::Uuid::from_str(\n            \
             \"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\",\n        )?)\n        .await?;\n    \
             println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn get_execution_job<'a>(
        &'a self,
        id: uuid::Uuid,
    ) -> Result<crate::types::ExecutionJobResponse, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "execution/jobs/{id}".replace("{id}", &format!("{}", id))
            ),
        );
        req = req.bearer_auth(&self.client.token);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "List verified durable outputs owned by the active user or organization.\n\n**Parameters:**\n\n- `id: uuid::Uuid`: The identifier. (required)\n- `limit: Option<u32>`: Maximum number of items returned by a single call\n- `page_token: Option<String>`: Token returned by previous call to retrieve the subsequent page\n- `sort_by: Option<crate::types::IdSortMode>`\n\n```rust,no_run\nuse std::str::FromStr;\nasync fn example_executor_list_execution_job_artifacts() -> anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let result: kittycad::types::ExecutionArtifactsResponse = client\n        .executor()\n        .list_execution_job_artifacts(\n            uuid::Uuid::from_str(\"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\")?,\n            Some(4 as u32),\n            Some(\"some-string\".to_string()),\n            Some(kittycad::types::IdSortMode::IdDescending),\n        )\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn list_execution_job_artifacts<'a>(
        &'a self,
        id: uuid::Uuid,
        limit: Option<u32>,
        page_token: Option<String>,
        sort_by: Option<crate::types::IdSortMode>,
    ) -> Result<crate::types::ExecutionArtifactsResponse, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "execution/jobs/{id}/artifacts".replace("{id}", &format!("{}", id))
            ),
        );
        req = req.bearer_auth(&self.client.token);
        let mut query_params = vec![];
        if let Some(p) = limit {
            query_params.push(("limit", format!("{}", p)));
        }

        if let Some(p) = page_token {
            query_params.push(("page_token", p));
        }

        if let Some(p) = sort_by {
            query_params.push(("sort_by", format!("{}", p)));
        }

        req = req.query(&query_params);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Download a verified private execution artifact with bounded \
             streaming.\n\n**Parameters:**\n\n- `artifact_id: uuid::Uuid`: Archive-scoped \
             artifact. (required)\n- `id: uuid::Uuid`: Owning job. (required)\n\nReturns the \
             successful HTTP response without reading its body. Inspect `headers()` for metadata \
             such as `Content-Disposition`, then use `bytes()` or `chunk()` to read the download. \
             Unsuccessful responses return an SDK error."]
    #[tracing::instrument]
    pub async fn download_execution_job_artifact_with_response<'a>(
        &'a self,
        artifact_id: uuid::Uuid,
        id: uuid::Uuid,
    ) -> Result<reqwest::Response, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "execution/jobs/{id}/artifacts/{artifact_id}"
                    .replace("{artifact_id}", &format!("{}", artifact_id))
                    .replace("{id}", &format!("{}", id))
            ),
        );
        req = req.bearer_auth(&self.client.token);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            Ok(resp)
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Download a verified private execution artifact with bounded streaming.\n\n**Parameters:**\n\n- `artifact_id: uuid::Uuid`: Archive-scoped artifact. (required)\n- `id: uuid::Uuid`: Owning job. (required)\n\n```rust,no_run\nuse std::str::FromStr;\nasync fn example_executor_download_execution_job_artifact() -> anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let result: bytes::Bytes = client\n        .executor()\n        .download_execution_job_artifact(\n            uuid::Uuid::from_str(\"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\")?,\n            uuid::Uuid::from_str(\"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\")?,\n        )\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[doc = "\n\nFor response headers or streaming access to the body, use [`download_execution_job_artifact_with_response`](Self::download_execution_job_artifact_with_response)."]
    #[tracing::instrument]
    pub async fn download_execution_job_artifact<'a>(
        &'a self,
        artifact_id: uuid::Uuid,
        id: uuid::Uuid,
    ) -> Result<bytes::Bytes, crate::types::error::Error> {
        let resp = self
            .download_execution_job_artifact_with_response(artifact_id, id)
            .await?;
        Ok(resp.bytes().await?)
    }

    #[doc = "Idempotently request cancellation of an execution job.\n\n**Parameters:**\n\n- `id: \
             uuid::Uuid`: The identifier. (required)\n\n```rust,no_run\nuse \
             std::str::FromStr;\nasync fn example_executor_cancel_execution_job() -> \
             anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let \
             result: kittycad::types::ExecutionJobResponse = client\n        .executor()\n        \
             .cancel_execution_job(uuid::Uuid::from_str(\n            \
             \"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\",\n        )?)\n        .await?;\n    \
             println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn cancel_execution_job<'a>(
        &'a self,
        id: uuid::Uuid,
    ) -> Result<crate::types::ExecutionJobResponse, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!(
                "{}/{}",
                self.client.base_url,
                "execution/jobs/{id}/cancel".replace("{id}", &format!("{}", id))
            ),
        );
        req = req.bearer_auth(&self.client.token);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Read a bounded binary-safe page from a verified execution log \
             archive.\n\n**Parameters:**\n\n- `id: uuid::Uuid`: The identifier. (required)\n- \
             `limit: Option<u32>`: Maximum returned bytes, 1 through 65536 (default 65536).\n- \
             `offset: Option<u64>`: Byte offset, starting at zero.\n- `stream: \
             Option<crate::types::ExecutionLogStream>`: Which stream to read; defaults to \
             stdout.\n\n```rust,no_run\nuse std::str::FromStr;\nasync fn \
             example_executor_get_execution_job_logs() -> anyhow::Result<()> {\n    let client = \
             kittycad::Client::new_from_env();\n    let result: \
             kittycad::types::ExecutionLogResponse = client\n        .executor()\n        \
             .get_execution_job_logs(\n            \
             uuid::Uuid::from_str(\"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\")?,\n            Some(4 \
             as u32),\n            Some(4 as u64),\n            \
             Some(kittycad::types::ExecutionLogStream::Stderr),\n        )\n        .await?;\n    \
             println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn get_execution_job_logs<'a>(
        &'a self,
        id: uuid::Uuid,
        limit: Option<u32>,
        offset: Option<u64>,
        stream: Option<crate::types::ExecutionLogStream>,
    ) -> Result<crate::types::ExecutionLogResponse, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "execution/jobs/{id}/logs".replace("{id}", &format!("{}", id))
            ),
        );
        req = req.bearer_auth(&self.client.token);
        let mut query_params = vec![];
        if let Some(p) = limit {
            query_params.push(("limit", format!("{}", p)));
        }

        if let Some(p) = offset {
            query_params.push(("offset", format!("{}", p)));
        }

        if let Some(p) = stream {
            query_params.push(("stream", format!("{}", p)));
        }

        req = req.query(&query_params);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Get immutable execution inputs. Lifecycle polling does not require this object.\n\n**Parameters:**\n\n- `id: uuid::Uuid`: The identifier. (required)\n\n```rust,no_run\nuse std::str::FromStr;\nasync fn example_executor_get_execution_job_specification() -> anyhow::Result<()> {\n    let client = kittycad::Client::new_from_env();\n    let result: kittycad::types::ExecutionJobSpecificationResponse = client\n        .executor()\n        .get_execution_job_specification(uuid::Uuid::from_str(\n            \"d9797f8d-9ad6-4e08-90d7-2ec17e13471c\",\n        )?)\n        .await?;\n    println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn get_execution_job_specification<'a>(
        &'a self,
        id: uuid::Uuid,
    ) -> Result<crate::types::ExecutionJobSpecificationResponse, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::GET,
            format!(
                "{}/{}",
                self.client.base_url,
                "execution/jobs/{id}/specification".replace("{id}", &format!("{}", id))
            ),
        );
        req = req.bearer_auth(&self.client.token);
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Execute a Zoo program in a specific language.\n\n**Parameters:**\n\n- `lang: \
             crate::types::CodeLanguage`: The language of the code. (required)\n- `output: \
             Option<String>`: The output file we want to get the contents for (the paths are \
             relative to where in litterbox it is being run). You can denote more than one file \
             with a comma separated list of string paths.\n\n```rust,no_run\nasync fn \
             example_executor_create_file_execution() -> anyhow::Result<()> {\n    let client = \
             kittycad::Client::new_from_env();\n    let result: kittycad::types::CodeOutput = \
             client\n        .executor()\n        .create_file_execution(\n            \
             kittycad::types::CodeLanguage::Python,\n            \
             Some(\"some-string\".to_string()),\n            \
             &bytes::Bytes::from(\"some-string\"),\n        )\n        .await?;\n    \
             println!(\"{:?}\", result);\n    Ok(())\n}\n```"]
    #[tracing::instrument]
    pub async fn create_file_execution<'a>(
        &'a self,
        lang: crate::types::CodeLanguage,
        output: Option<String>,
        body: &bytes::Bytes,
    ) -> Result<crate::types::CodeOutput, crate::types::error::Error> {
        let mut req = self.client.client.request(
            http::Method::POST,
            format!(
                "{}/{}",
                self.client.base_url,
                "file/execute/{lang}".replace("{lang}", &format!("{}", lang))
            ),
        );
        req = req.bearer_auth(&self.client.token);
        let mut query_params = vec![];
        if let Some(p) = output {
            query_params.push(("output", p));
        }

        req = req.query(&query_params);
        req = req.body(body.clone());
        let resp = req.send().await?;
        let status = resp.status();
        if status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            serde_json::from_str(&text).map_err(|err| {
                crate::types::error::Error::from_serde_error(
                    crate::types::error::SerdeError::new(text.to_string(), err),
                    status,
                )
            })
        } else {
            let text = resp.text().await.unwrap_or_default();
            Err(crate::types::error::Error::Server {
                body: text.to_string(),
                status,
            })
        }
    }

    #[doc = "Create a terminal.\n\nAttach to a docker container to create an interactive terminal."]
    #[tracing::instrument]
    #[cfg(not(target_arch = "wasm32"))]
    pub async fn create_term<'a>(
        &'a self,
    ) -> Result<(reqwest::Upgraded, http::HeaderMap), crate::types::error::Error> {
        let mut req = self.client.client_http1_only.request(
            http::Method::GET,
            format!("{}/{}", self.client.base_url, "ws/executor/term"),
        );
        req = req.bearer_auth(&self.client.token);
        req = req
            .header(reqwest::header::CONNECTION, "Upgrade")
            .header(reqwest::header::UPGRADE, "websocket")
            .header(reqwest::header::SEC_WEBSOCKET_VERSION, "13")
            .header(
                reqwest::header::SEC_WEBSOCKET_KEY,
                base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    rand::random::<[u8; 16]>(),
                ),
            );
        let resp = req.send().await?;
        let headers = resp.headers().clone();
        if resp.status().is_client_error() || resp.status().is_server_error() {
            let status = resp.status();
            let url = resp.url().to_string();
            let body = resp
                .text()
                .await
                .unwrap_or_else(|_| "<error reading body>".to_owned());
            return Err(crate::types::error::Error::UnexpectedResponse {
                url,
                status,
                body,
                headers: Box::new(headers),
            });
        }

        let upgraded = resp
            .upgrade()
            .await
            .map_err(crate::types::error::Error::RequestError)?;
        Ok((upgraded, headers))
    }
}
