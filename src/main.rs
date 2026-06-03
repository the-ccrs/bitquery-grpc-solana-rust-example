use anyhow::Result;
use chrono::Utc;
use futures_util::StreamExt;
use std::time::Duration;
use tonic::{
    Request,
    metadata::MetadataValue,
    transport::{Channel, ClientTlsConfig},
};

pub mod solana_corecast {
    tonic::include_proto!("solana_corecast");
}
pub mod solana_messages {
    tonic::include_proto!("solana_messages");
}

use solana_corecast::{AddressFilter, SubscribeTradesRequest, core_cast_client::CoreCastClient};

const SERVER_ADDR: &str = "https://corecast.bitquery.io:443";
const PUMP_FUN_PROGRAM: &str = "6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P";

#[tokio::main]
async fn main() -> Result<()> {
    let cert_path =
        std::env::var("SSL_CERT_PATH").unwrap_or_else(|_| "/etc/ssl/cert.pem".to_string());
    let pem = tokio::fs::read(&cert_path).await?;
    let cert = tonic::transport::Certificate::from_pem(pem);

    let tls = ClientTlsConfig::new()
        .domain_name("corecast.bitquery.io")
        .ca_certificate(cert);

    let channel = Channel::from_shared(SERVER_ADDR)?
        .tls_config(tls)?
        .connect()
        .await?;

    let mut client = CoreCastClient::new(channel);

    let request_body = SubscribeTradesRequest {
        program: Some(AddressFilter {
            addresses: vec![PUMP_FUN_PROGRAM.to_string()],
        }),
        pool: None,
        token: None,
        trader: None,
    };

    let auth_token = format!("Bearer {}", std::env::var("AUTH_TOKEN")?);
    let mut request = Request::new(request_body);
    request.metadata_mut().insert(
        "authorization",
        MetadataValue::try_from(auth_token.as_str())?,
    );

    println!("Connected to CoreCast");
    println!("Streaming dex_trades…\n");

    let response = client.dex_trades(request).await?;
    let mut stream = response.into_inner();

    while let Some(msg) = stream.next().await {
        let msg = match msg {
            Ok(m) => m,
            Err(e) => {
                println!("stream error: {e}");
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            }
        };

        let Some(trade) = msg.trade else {
            continue;
        };

        println!("========================================");
        println!("TIME : {}", Utc::now());
        println!("TRADE : {:#?}", trade);
        println!("========================================\n");
    }

    Ok(())
}
