use std::io;
use std::time::Duration;

use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

use crate::catalog_store::Fetcher;

pub const CATALOG_URL: &str = "https://discord.com/api/v9/applications/detectable";

const TIMEOUT: Duration = Duration::from_secs(60);
const MAX_BYTES: u64 = 64 * 1024 * 1024;

pub struct HttpFetcher;

impl Fetcher for HttpFetcher {
    fn fetch(&self) -> io::Result<String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .tls_config(
                TlsConfig::builder()
                    .provider(TlsProvider::NativeTls)
                    .root_certs(RootCerts::PlatformVerifier)
                    .build(),
            )
            .build()
            .into();
        agent
            .get(CATALOG_URL)
            .call()
            .and_then(|mut response| {
                response
                    .body_mut()
                    .with_config()
                    .limit(MAX_BYTES)
                    .read_to_string()
            })
            .map_err(ureq::Error::into_io)
    }
}
