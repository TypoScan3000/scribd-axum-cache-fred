//!
//! The tower-cache-fred middleware is intended to be a route-layer middleware that can cache
//! responses for specific routes such as in a RESTful API.
//!
//! This should not be used to cache routes which require a user-scope or data associated with a
//! cookie/session associated with the request.

use fred::interfaces::ClientLike;
use std::sync::Arc;
use std::task::{Context, Poll};
use tower::{Layer, Service};
use tracing::log::*;

use crate::strategy::{CacheStrategy, RouteKey};

/// Different strategies for generating cache keys
pub mod strategy;

/// A caching layer that can be added to any [tower] compatible [Service]
#[derive(Debug, Clone)]
pub struct CacheLayer<VK>
where
    VK: ClientLike,
{
    valkey: VK,
}

impl<VK> CacheLayer<VK>
where
    VK: ClientLike,
{
    pub fn with_valkey(valkey: VK) -> Self {
        Self { valkey }
    }
}

impl<S, R, VK> Layer<S> for CacheLayer<VK>
where
    VK: ClientLike + std::fmt::Debug,
{
    type Service = Cache<S, R, VK>;
    fn layer(&self, inner: S) -> Self::Service {
        debug!("Configuring a CacheLayer with valkey: {:?}", &self.valkey);
        Cache {
            inner,
            valkey: self.valkey.clone(),
            strategy: Arc::new(RouteKey::default()),
        }
    }
}

/// The actual middleware which performs the logic of retrieving potential values from the
/// configured [ClientLike] Valkey instance. When an entry is found that is returned imnmediately
/// and the wrapped route is **not** called.
///
/// If no entry has been cached, the wrapped route _is_ called and its response payload will be
/// cached into the [ClientLike] Valkey instance.
#[derive(Clone)]
pub struct Cache<S, R, VK>
where
    VK: ClientLike,
{
    /// The inner [Service] for propogating the middleware chain
    inner: S,
    /// An initialized Valkey [ClientLike] implementation.
    valkey: VK,
    // The caching strategy to use for computing keys
    strategy: Arc<dyn CacheStrategy<S, R>>,
}

impl<S, VK, R> Service<R> for Cache<S, R, VK>
where
    S: Service<R>,
    VK: ClientLike,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = S::Future;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.inner.poll_ready(cx)
    }

    /// The middleware call. This is responsible for looking up the response in the cache
    fn call(&mut self, request: R) -> Self::Future {
        // Insert log statement here or other functionality
        println!("lol");
        //println!("request = {:?}, target = {:?}", request, self.target);
        self.inner.call(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use fred::types::config::Config;
    use fred::{mocks::Echo, types::Builder};
    use std::sync::Arc;

    #[test]
    fn test_basic() {}

    #[tokio::test]
    async fn test_axum_layer() -> anyhow::Result<()> {
        use axum::{Extension, Router, routing::get};
        use tower::ServiceBuilder;

        async fn handler() {}
        #[derive(Clone)]
        struct State {}

        let config = Config {
            mocks: Some(Arc::new(Echo)),
            ..Default::default()
        };
        let valkey = Builder::from_config(config).build()?;
        valkey.init().await?;

        let app: Router<State> = Router::new()
            .route("/", get(handler))
            .layer(CacheLayer::with_valkey(valkey))
            .layer(ServiceBuilder::new().layer(Extension(State {})));
        Ok(())
    }
}
