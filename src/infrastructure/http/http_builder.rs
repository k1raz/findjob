use crate::infrastructure::http::http_client::{HttpClient, InnerClient};
use crate::infrastructure::http::proxy_connector::MultiProxyConnector;
use hyper_http_proxy::{Intercept, Proxy, ProxyConnector};
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

#[derive(Clone)]
pub struct HttpBuilder {
    pub proxies: Vec<String>,
}

impl HttpBuilder {
    fn parse_proxy(url: &str) -> hyper::Uri {
        if let Some((scheme, rest)) = url.split_once("://") {
            let parts: Vec<&str> = rest.split(':').collect();
            if parts.len() == 4 {
                let host = parts[0];
                let port = parts[1];
                let user = parts[2];
                let pass = parts[3];
                let formatted = format!("{}://{}:{}@{}:{}", scheme, user, pass, host, port);
                return formatted
                    .parse()
                    .expect("Failed to parse normalized proxy URL");
            }
        }
        url.parse().expect("Invalid proxy URL format")
    }

    pub fn build(&self) -> HttpClient {
        let mut base_connector = HttpConnector::new();
        base_connector.enforce_http(false);

        let https_connector = hyper_rustls::HttpsConnectorBuilder::new()
            .with_native_roots()
            .expect("Failed to load native roots")
            .https_or_http()
            .enable_http1()
            .build();

        if self.proxies.is_empty() {
            let client = Client::builder(TokioExecutor::new()).build(https_connector);
            return HttpClient {
                inner: InnerClient::Direct(client),
                connector: None,
            };
        }

        let proxy_list: Vec<ProxyConnector<HttpsConnector<HttpConnector>>> = self
            .proxies
            .iter()
            .map(|url_str| {
                let uri = if let Ok(uri) = url_str.parse::<hyper::Uri>() {
                    if uri.authority().is_some()
                        && !url_str.contains("@")
                        && url_str.split(':').count() > 3
                    {
                        Self::parse_proxy(url_str)
                    } else {
                        uri
                    }
                } else {
                    Self::parse_proxy(url_str)
                };

                let proxy = Proxy::new(Intercept::All, uri);
                ProxyConnector::from_proxy(https_connector.clone(), proxy).unwrap()
            })
            .collect();

        let multi_connector = Arc::new(MultiProxyConnector {
            proxies: proxy_list,
            current_idx: AtomicUsize::new(0),
        });

        let initial_connector = multi_connector.proxies[0].clone();
        let client = Client::builder(TokioExecutor::new()).build(initial_connector);

        HttpClient {
            inner: InnerClient::Proxy(client),
            connector: Some(multi_connector),
        }
    }
}
