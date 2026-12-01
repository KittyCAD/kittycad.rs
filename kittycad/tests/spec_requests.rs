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
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: \
         close\r\n\r\n",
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
