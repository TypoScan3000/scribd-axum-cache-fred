//!
//! This module defines the trait and different strategies used to create a cache key for a
//! response
//!
use fred::types::Key;
use http::Request;
use tower::Service;
use tracing::log::*;

use std::time::Duration;

/// Trait used for extensible definition of caching strategies for the middleware
pub trait CacheStrategy<S, R>
where
    S: Service<R>,
{
    /// The default time to live for all cached entries
    ///
    /// This can be overridden by different strategies but defaults to **1 day**
    fn ttl(&self) -> Duration {
        Duration::from_secs(86_400)
    }

    /// Compute the key for caching.
    ///
    /// This function will receive the [Request] sent into the handler _and_ the [Response] so that
    /// it may use either or both to compute the key information for Valkey
    fn computed_key<T>(&self, req: Request<T>, res: S::Response) -> (Duration, Key);
}

/// A caching strategy which uses the default ttl for all cache keys and uses the (method, path) of
/// the request route to compute a key.
///
/// This caching strategy should only be used in cases where _all_ requests to a given route should
/// receive the same response(s) and should **not** be used for user-specific or other protected
/// routes.
#[derive(Debug, Default, Clone)]
pub struct RouteKey {}

impl<S, R> CacheStrategy<S, R> for RouteKey
where
    S: Service<R>,
{
    fn computed_key<T>(&self, req: Request<T>, _res: S::Response) -> (Duration, Key) {
        let key = format!("{}-{}", req.method(), req.uri().path());
        trace!("computed a cache key of `{key}`");
        (<RouteKey as CacheStrategy<T, S>>::ttl(self), key.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {}
}
