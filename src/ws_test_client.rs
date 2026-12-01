/*
* wss connection test, with mutual TLS (Stage 1).
*
* - 'WS_URL' (compile time env.var.) tells the server, e.g. "wss://192.168.1.100:8765".
* - Server is verified against our own CA (no public CA bundle).
* - Edge authenticates with its device certificate + key (from 'pki/out/devices/{EDGE_DEVICE_ID}.*';
*   'build.rs' places NUL-terminated copies in 'tmp/certs/').
*/
use embassy_time::{Duration, Instant, Timer};
use esp_idf_svc::{
    tls::X509,
    ws::{
        client::{ EspWebSocketClient, EspWebSocketClientConfig, EspWebSocketTransport, WebSocketEventType, },
        FrameType
    },
};

use log::{debug, error, info, warn};
use core::time::Duration as CoreDuration;

const WS_URL: &str = option_env!("WS_URL").unwrap();

// Evaluated at compile time; a missing NUL would be a build error.
//
// Note: Cannot directly 'include_bytes!' from a path that includes the 'EDGE_DEVICE_ID' in it.
//
const CA_CERT: X509<'static> = X509::pem_until_nul(include_bytes!("../tmp/certs/ca.crt"));
const DEVICE_CERT: X509<'static> = X509::pem_until_nul(include_bytes!("../tmp/certs/device.crt"));
const DEVICE_KEY: X509<'static> = X509::pem_until_nul(include_bytes!("../tmp/certs/device.key"));

/// Connect, send one text message, and keep the client (returned) so the connection stays up.
pub async fn run() -> EspWebSocketClient<'static> {
    let url = WS_URL;

    let config = EspWebSocketClientConfig {
        transport: EspWebSocketTransport::TransportOverSSL,
        server_cert: Some(CA_CERT),         // trust anchor: our CA only
        client_cert: Some(DEVICE_CERT),
        client_key: Some(DEVICE_KEY),
        task_stack: 8192,                   // TLS handshake runs in the client's task
        ..Default::default()
    };

    info!("wss: connecting to {url}");
    let mut client = match EspWebSocketClient::new(url, &config, CoreDuration::from_secs(10), |ev| {
        match ev {
            Ok(ev) => match &ev.event_type {
                WebSocketEventType::Connected => info!("wss: connected"),
                WebSocketEventType::Disconnected => warn!("wss: disconnected"),
                WebSocketEventType::Text(msg) => match msg.complete_str() {
                    Some(Ok(s)) => info!("wss: received: {s:?}"),
                    _ => info!("wss: received a text chunk ({} bytes)", msg.data().len()),
                },
                WebSocketEventType::Close(reason) => info!("wss: closed by server: {reason:?}"),
                _ => {}
            },
            // 'esp_websocket_client' >= 1.x emits events that 'esp-idf-svc' 0.54 doesn't know
            // ('BEGIN', 'HEADER_RECEIVED', 'FINISH'); it reports them as 'ESP_ERR_INVALID_ARG'. Harmless.
            Err(e) if e.0.code() == esp_idf_svc::sys::ESP_ERR_INVALID_ARG => {
                debug!("wss: unknown event type (ignored)");
            }
            Err(e) => error!("wss: error: {e:?}"),
        }
    }) {
        Ok(c) => c,
        Err(e) => {
            panic!("wss: client creation failed: {e:?}");
        }
    };

    // Connecting happens in the client's own task; wait for it without blocking the executor.
    let t0 = Instant::now();
    while !client.is_connected() {
        if t0.elapsed() > Duration::from_secs(15) {
            error!("wss: not connected after 15s (see the TLS errors above)");
            return client;    // keeps retrying in the background
        }
        Timer::after(Duration::from_millis(100)).await;
    }

    let msg = "hello from Edge";
    match client.send(FrameType::Text(false), msg.as_bytes()) {
        Ok(()) => info!("wss: sent: {msg:?}"),
        Err(e) => error!("wss: send failed: {e:?}"),
    }

    client
}
