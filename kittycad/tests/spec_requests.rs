#![cfg(feature = "requests")]

use std::{
    io::{Read, Write},
    net::TcpListener,
    thread::JoinHandle,
    time::Duration,
};

struct Request {
    headers: String,
    body: Vec<u8>,
}

fn mock_response(
    status: &str,
    content_type: &str,
    body: &[u8],
) -> (kittycad::Client, JoinHandle<Request>) {
    mock_response_with_headers(status, content_type, &[], body)
}

fn mock_response_with_headers(
    status: &str,
    content_type: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> (kittycad::Client, JoinHandle<Request>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let headers = headers
        .iter()
        .map(|(name, value)| format!("{name}: {value}\r\n"))
        .collect::<String>();
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: \
         close\r\n{headers}\r\n",
        body.len()
    );
    let body = body.to_vec();
    let request = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut bytes = Vec::new();
        let mut chunk = [0; 4096];
        let header_end = loop {
            let len = socket.read(&mut chunk).unwrap();
            assert!(len > 0);
            bytes.extend_from_slice(&chunk[..len]);
            if let Some(end) = bytes.windows(4).position(|value| value == b"\r\n\r\n") {
                break end + 4;
            }
        };
        let headers = String::from_utf8(bytes[..header_end].to_vec()).unwrap();
        let content_length = headers
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
            .map(|(_, value)| value.trim().parse::<usize>().unwrap())
            .unwrap_or_default();
        while bytes.len() - header_end < content_length {
            let len = socket.read(&mut chunk).unwrap();
            assert!(len > 0);
            bytes.extend_from_slice(&chunk[..len]);
        }
        socket.write_all(response.as_bytes()).unwrap();
        socket.write_all(&body).unwrap();
        Request {
            headers,
            body: bytes[header_end..].to_vec(),
        }
    });
    let mut client = kittycad::Client::new("test-token");
    client.set_base_url(format!("http://{address}"));
    (client, request)
}

#[tokio::test]
async fn binary_downloads_preserve_non_utf8_bytes() {
    let data = b"\x00\xff\x80archive\r\n";
    let id = uuid::Uuid::nil();
    for media_type in [
        "application/octet-stream",
        "application/x-tar",
        "image/png",
        "application/pdf",
    ] {
        let (client, request) = mock_response("200 OK", media_type, data);
        let downloaded = match media_type {
            "application/octet-stream" => {
                client
                    .executor()
                    .download_execution_job_artifact(id, id)
                    .await
            }
            "application/x-tar" => client.projects().download_public(None, None, id).await,
            "image/png" => client.projects().get_public_thumbnail(id).await,
            _ => {
                client
                    .orgs()
                    .download_dataset_conversion_original(id, id)
                    .await
            }
        };
        assert_eq!(downloaded.unwrap().as_ref(), data);
        assert!(request.join().unwrap().headers.starts_with("GET "));
    }
}

#[tokio::test]
async fn binary_download_responses_preserve_headers_and_bytes() {
    let data = b"\x00\xff\x80archive\r\n";
    let id = uuid::Uuid::nil();
    let conversion_id = uuid::Uuid::from_u128(1);
    let disposition = "attachment; filename=\"bracket.step\"; filename*=UTF-8''bracket.step";
    for operation in ["dataset_original", "dataset_bulk", "project"] {
        let (client, request) = mock_response_with_headers(
            "200 OK",
            "application/octet-stream",
            &[
                ("Content-Disposition", disposition),
                ("X-Api-Call-Id", "download-123"),
            ],
            data,
        );
        let response = match operation {
            "dataset_original" => {
                client
                    .orgs()
                    .download_dataset_conversion_original_with_response(conversion_id, id)
                    .await
            }
            "dataset_bulk" => {
                client
                    .orgs()
                    .download_dataset_successful_kcl_bulk_with_response(id)
                    .await
            }
            _ => {
                client
                    .projects()
                    .download_with_response(
                        Some(vec![conversion_id]),
                        Some(kittycad::types::ProjectArchiveFormat::Zip),
                        id,
                    )
                    .await
            }
        }
        .unwrap();
        assert_eq!(response.status(), reqwest::StatusCode::OK);
        assert_eq!(response.headers()["content-disposition"], disposition);
        assert_eq!(
            response.headers()["content-type"],
            "application/octet-stream"
        );
        assert_eq!(response.headers()["x-api-call-id"], "download-123");
        assert_eq!(response.bytes().await.unwrap().as_ref(), data);
        let request = request.join().unwrap();
        let path = match operation {
            "dataset_original" => {
                format!("/org/datasets/{id}/conversions/{conversion_id}/original")
            }
            "dataset_bulk" => format!("/org/datasets/{id}/bulk-download/kcl"),
            _ => format!("/user/projects/{id}/download?file_ids={conversion_id}&format=zip"),
        };
        assert!(request
            .headers
            .starts_with(&format!("GET {path} HTTP/1.1\r\n")));
        assert!(request
            .headers
            .to_ascii_lowercase()
            .contains("authorization: bearer test-token\r\n"));
    }
}

#[tokio::test]
async fn binary_download_response_body_can_be_streamed_without_filename_header() {
    let data = b"\x00\xff\x80archive\r\n";
    let (client, request) = mock_response("200 OK", "application/x-tar", data);
    let mut response = client
        .orgs()
        .download_dataset_successful_kcl_bulk_with_response(uuid::Uuid::nil())
        .await
        .unwrap();
    assert!(response.headers().get("content-disposition").is_none());
    let mut downloaded = Vec::new();
    while let Some(chunk) = response.chunk().await.unwrap() {
        downloaded.extend_from_slice(&chunk);
    }
    assert_eq!(downloaded, data);
    request.join().unwrap();
}

#[tokio::test]
async fn binary_download_errors_preserve_status_and_body() {
    let id = uuid::Uuid::nil();
    for with_response in [false, true] {
        let (client, request) = mock_response("404 Not Found", "text/plain", b"missing conversion");
        let error = if with_response {
            client
                .orgs()
                .download_dataset_conversion_original_with_response(id, id)
                .await
                .unwrap_err()
        } else {
            client
                .orgs()
                .download_dataset_conversion_original(id, id)
                .await
                .unwrap_err()
        };
        let kittycad::types::error::Error::Server { status, body } = error else {
            panic!("expected an SDK server error");
        };
        assert_eq!(status, reqwest::StatusCode::NOT_FOUND);
        assert_eq!(body, "missing conversion");
        request.join().unwrap();
    }
}

#[tokio::test]
async fn project_uploads_send_metadata_and_named_files() {
    use kittycad::types::multipart::Attachment;
    use serde_json::json;

    let id = uuid::Uuid::nil();
    for operation in ["create", "update", "version"] {
        let (client, request) = mock_response("400 Bad Request", "text/plain", b"test response");
        let attachments = vec![Attachment {
            name: "root".into(),
            filepath: Some("parts/bracket.kcl".into()),
            content_type: Some("text/plain".into()),
            data: b"cube = 1".to_vec(),
        }];
        let mut metadata = json!({"title": "Bracket", "entrypoint_path": "parts/bracket.kcl"});
        if operation == "version" {
            metadata["parent_version_id"] = json!(id);
        } else {
            metadata["category_ids"] = json!([]);
        }
        let result = match operation {
            "create" => client
                .projects()
                .create(
                    attachments,
                    &serde_json::from_value(metadata.clone()).unwrap(),
                )
                .await
                .map(|_| ()),
            "update" => client
                .projects()
                .update(
                    attachments,
                    id,
                    &serde_json::from_value(metadata.clone()).unwrap(),
                )
                .await
                .map(|_| ()),
            _ => client
                .projects()
                .create_version(
                    attachments,
                    id,
                    &serde_json::from_value(metadata.clone()).unwrap(),
                )
                .await
                .map(|_| ()),
        };
        assert_eq!(
            result.unwrap_err().status(),
            Some(reqwest::StatusCode::BAD_REQUEST)
        );
        let request = request.join().unwrap();
        let boundary = request
            .headers
            .lines()
            .find_map(|line| line.split_once("boundary=").map(|(_, boundary)| boundary))
            .unwrap();
        let body = String::from_utf8(request.body).unwrap();
        let parts: Vec<_> = body
            .split(&format!("--{boundary}"))
            .filter_map(|part| part.split_once("\r\n\r\n"))
            .collect();
        assert_eq!(parts.len(), 2);
        assert!(parts[0].0.contains("name=\"body\""));
        assert!(parts[0].0.contains("application/json"));
        let actual: serde_json::Value = serde_json::from_str(parts[0].1.trim()).unwrap();
        assert_eq!(actual, metadata);
        assert!(parts[1].0.contains("name=\"root\""));
        assert!(parts[1].0.contains("filename=\"parts/bracket.kcl\""));
        assert_eq!(parts[1].1, "cube = 1\r\n");
    }
}
