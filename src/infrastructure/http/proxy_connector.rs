use hyper_http_proxy::ProxyConnector;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::connect::HttpConnector;
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct MultiProxyConnector {
    pub proxies: Vec<ProxyConnector<HttpsConnector<HttpConnector>>>,
    pub current_idx: AtomicUsize,
}

impl MultiProxyConnector {
    pub fn next(&self) -> Option<ProxyConnector<HttpsConnector<HttpConnector>>> {
        if self.proxies.is_empty() {
            return None;
        }

        let idx = self.current_idx.fetch_add(1, Ordering::SeqCst) % self.proxies.len();
        Some(self.proxies[idx].clone())
    }
}
