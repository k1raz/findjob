use crate::infrastructure::http::proxy_connector::MultiProxyConnector;
use bytes::Bytes;
use http_body_util::Full;
use hyper::Response;
use hyper::body::Incoming;
use hyper_http_proxy::ProxyConnector;
use hyper_rustls::HttpsConnector;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use std::sync::Arc;

pub enum InnerClient {
    Proxy(Client<ProxyConnector<HttpsConnector<HttpConnector>>, Full<Bytes>>),
    Direct(Client<HttpsConnector<HttpConnector>, Full<Bytes>>),
}

pub struct HttpClient {
    pub inner: InnerClient,
    pub connector: Option<Arc<MultiProxyConnector>>,
}

impl HttpClient {
    pub async fn get(
        &self,
        uri: hyper::Uri,
    ) -> Result<Response<Incoming>, Box<dyn std::error::Error + Send + Sync>> {
        match &self.inner {
            InnerClient::Proxy(c) => Ok(c.get(uri).await?),
            InnerClient::Direct(c) => Ok(c.get(uri).await?),
        }
    }

    pub async fn request(
        &self,
        req: hyper::Request<Full<Bytes>>,
    ) -> Result<Response<Incoming>, Box<dyn std::error::Error + Send + Sync>> {
        match &self.inner {
            InnerClient::Proxy(c) => Ok(c.request(req).await?),
            InnerClient::Direct(c) => Ok(c.request(req).await?),
        }
    }
}
