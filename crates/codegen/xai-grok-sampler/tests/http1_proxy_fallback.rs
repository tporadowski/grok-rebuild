//! A proxy that selects HTTP/2 in TLS, then speaks HTTP/1.1, makes the h2
//! client fail with a protocol error. The sampling retry must send that
//! request again on an HTTP/1.1 client instead of stopping on the error.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use rcgen::{BasicConstraints, CertificateParams, IsCa, KeyPair};
use rustls::ServerConnection;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, pem::PemObject};
use rustls::server::ServerConfig;
use tokio::sync::mpsc;
use xai_grok_sampler::{RequestId, RetryPolicy, SamplerActor, SamplerConfig, SamplingClient};
use xai_grok_sampling_types::{
    ContentPart, ConversationItem, ConversationRequest, SamplingError, UserItem,
};
use xai_grok_test_support::TestSandbox;

struct TlsMaterial {
    ca_pem: String,
    server_cert_pem: String,
    server_key_pem: String,
}

struct ProxyCounts {
    h2: AtomicUsize,
    http1: AtomicUsize,
}

fn tls_material() -> TlsMaterial {
    let ca_key = KeyPair::generate().expect("generate CA key");
    let mut ca_params = CertificateParams::new(Vec::new()).expect("CA params");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    let ca_cert = ca_params.self_signed(&ca_key).expect("self-sign CA");

    let server_key = KeyPair::generate().expect("generate server key");
    let server_params =
        CertificateParams::new(vec!["localhost".to_owned()]).expect("server params");
    let server_cert = server_params
        .signed_by(&server_key, &ca_cert, &ca_key)
        .expect("sign server cert");

    TlsMaterial {
        ca_pem: ca_cert.pem(),
        server_cert_pem: server_cert.pem(),
        server_key_pem: server_key.serialize_pem(),
    }
}

fn server_config(material: &TlsMaterial) -> Arc<ServerConfig> {
    let certs = CertificateDer::pem_slice_iter(material.server_cert_pem.as_bytes())
        .collect::<Result<Vec<_>, _>>()
        .expect("parse server certificate");
    let key = PrivateKeyDer::from_pem_slice(material.server_key_pem.as_bytes())
        .expect("parse server key");
    let mut config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .expect("server config");
    // Prefer h2 so a client that offers both negotiates HTTP/2. An HTTP/1.1-only
    // client still matches the second protocol.
    config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Arc::new(config)
}

fn sse_kept() -> String {
    let chunk = r#"{"id":"chatcmpl-test","object":"chat.completion.chunk","created":1234567890,"model":"test-model","choices":[{"index":0,"delta":{"role":"assistant","content":"kept"},"finish_reason":"stop"}]}"#;
    let usage = r#"{"id":"chatcmpl-test","object":"chat.completion.chunk","created":1234567890,"model":"test-model","choices":[],"usage":{"prompt_tokens":10,"completion_tokens":1,"total_tokens":11}}"#;
    format!("data: {chunk}\n\ndata: {usage}\n\ndata: [DONE]\n\n")
}

fn headers_complete(buf: &[u8]) -> bool {
    buf.windows(4).any(|window| window == b"\r\n\r\n")
}

/// HTTP/2 connections are refused with GOAWAY / PROTOCOL_ERROR. HTTP/1.1
/// connections get a finished chat completion.
fn serve_one(mut sock: TcpStream, config: &Arc<ServerConfig>, counts: &ProxyCounts) {
    let _ = sock.set_read_timeout(Some(Duration::from_secs(3)));
    let _ = sock.set_write_timeout(Some(Duration::from_secs(3)));
    let Ok(mut conn) = ServerConnection::new(Arc::clone(config)) else {
        return;
    };
    let deadline = Instant::now() + Duration::from_secs(3);
    while conn.is_handshaking() {
        if Instant::now() >= deadline || conn.complete_io(&mut sock).is_err() {
            return;
        }
    }
    let alpn = conn.alpn_protocol().map(|protocol| protocol.to_vec());
    let mut tls = rustls::StreamOwned::new(conn, sock);
    match alpn.as_deref() {
        Some(b"h2") => {
            counts.h2.fetch_add(1, Ordering::SeqCst);
            let mut preface = [0u8; 64];
            let _ = tls.read(&mut preface);
            // Empty SETTINGS, then GOAWAY / PROTOCOL_ERROR. The h2 client renders
            // that reason as "unspecific protocol error detected".
            let _ = tls.write_all(&[
                0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x07, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
            ]);
            let _ = tls.flush();
        }
        Some(b"http/1.1") => {
            counts.http1.fetch_add(1, Ordering::SeqCst);
            let mut received = Vec::new();
            let mut buf = [0u8; 1024];
            while !headers_complete(&received) {
                match tls.read(&mut buf) {
                    Ok(0) | Err(_) => return,
                    Ok(n) => received.extend_from_slice(&buf[..n]),
                }
            }
            let body = sse_kept();
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = tls.write_all(response.as_bytes());
            let _ = tls.flush();
        }
        _ => {}
    }
}

fn spawn_proxy(material: &TlsMaterial) -> (String, Arc<ProxyCounts>, Arc<AtomicBool>) {
    let config = server_config(material);
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind proxy");
    listener.set_nonblocking(true).expect("nonblocking");
    let port = listener.local_addr().expect("addr").port();
    let counts = Arc::new(ProxyCounts {
        h2: AtomicUsize::new(0),
        http1: AtomicUsize::new(0),
    });
    let stop = Arc::new(AtomicBool::new(false));
    let counts_bg = Arc::clone(&counts);
    let stop_bg = Arc::clone(&stop);
    thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !stop_bg.load(Ordering::SeqCst) && Instant::now() < deadline {
            match listener.accept() {
                Ok((sock, _)) => serve_one(sock, &config, &counts_bg),
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });
    (format!("https://localhost:{port}/v1"), counts, stop)
}

fn user_request() -> ConversationRequest {
    ConversationRequest {
        items: vec![ConversationItem::User(UserItem {
            content: vec![ContentPart::Text {
                text: Arc::<str>::from("hi"),
            }],
            ..Default::default()
        })],
        ..Default::default()
    }
}

fn config_for(base_url: &str) -> SamplerConfig {
    SamplerConfig {
        api_key: Some("test-key".to_owned()),
        base_url: base_url.to_owned(),
        model: "test-model".to_owned(),
        max_completion_tokens: Some(64),
        context_window: 8_000,
        max_retries: Some(3),
        idle_timeout_secs: Some(5),
        ..SamplerConfig::default()
    }
}

fn cause_chain(err: &SamplingError) -> String {
    err.detail_with_causes()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn request_retries_over_http1_when_proxy_does_not_negotiate_http2() {
    let sandbox = TestSandbox::new();
    let material = tls_material();
    let ca_path = sandbox.root().join("ca.crt");
    std::fs::write(&ca_path, &material.ca_pem).expect("write CA");
    // SAFETY: this binary's first client build reads the extra-CA path once.
    // The proxy vars are cleared so the request connects to the local listener.
    unsafe {
        std::env::set_var("GROK_EXTRA_CA_BUNDLE", &ca_path);
        std::env::remove_var("GROK_MAX_RETRIES");
        for name in [
            "HTTPS_PROXY",
            "https_proxy",
            "HTTP_PROXY",
            "http_proxy",
            "ALL_PROXY",
            "all_proxy",
        ] {
            std::env::remove_var(name);
        }
    }
    // Install the process rustls provider before the proxy builds its own config.
    drop(SamplingClient::new(config_for("https://localhost/v1")).expect("install TLS provider"));

    let (base_url, counts, stop) = spawn_proxy(&material);
    let probe = SamplingClient::new(config_for(&base_url)).expect("probe client");
    let probe_err = match probe.conversation_stream(user_request()).await {
        Ok(_stream) => panic!("HTTP/2 against this proxy must fail before a stream starts"),
        Err(err) => err,
    };
    let probe_detail = cause_chain(&probe_err);
    assert!(
        probe_detail.to_ascii_lowercase().contains("protocol error"),
        "the proxy's HTTP/2 refusal must surface as a protocol error, got {probe_detail}"
    );
    assert!(
        counts.h2.load(Ordering::SeqCst) >= 1,
        "the first attempt must have negotiated HTTP/2"
    );

    let (event_tx, _event_rx) = mpsc::unbounded_channel();
    let handle = SamplerActor::spawn(config_for(&base_url), RetryPolicy::default(), event_tx);
    let collected = handle
        .submit_and_collect(RequestId::from("http1-fallback"), user_request())
        .await;
    stop.store(true, Ordering::SeqCst);

    let (response, _) = collected.unwrap_or_else(|err| {
        panic!(
            "the request must succeed on HTTP/1.1 after the protocol error, got {}",
            cause_chain(&err)
        )
    });
    let assistant = response.assistant().expect("assistant text");
    assert_eq!(assistant.content.as_ref(), "kept");
    assert!(
        counts.http1.load(Ordering::SeqCst) >= 1,
        "the successful attempt must have been HTTP/1.1, h2={}, http1={}",
        counts.h2.load(Ordering::SeqCst),
        counts.http1.load(Ordering::SeqCst)
    );
}
