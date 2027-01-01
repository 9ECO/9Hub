//! Tells whether an upstream request is still waiting for a connection (DNS, TCP,
//! TLS), so a client that gives up then is not charged for a prompt nobody received.

use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll};

use tower_layer::Layer;
use tower_service::Service;

tokio::task_local! {
    static CONNECTING: Arc<AtomicBool>;
}

/// Run `send` with `flag` true while it opens a new connection. The client must
/// have been built with [`ConnectLayer`].
pub(crate) async fn track<F: Future>(flag: Arc<AtomicBool>, send: F) -> F::Output {
    let out = CONNECTING.scope(flag.clone(), send).await;
    flag.store(false, Ordering::Relaxed);
    out
}

/// reqwest connector layer that maintains the flag of [`track`].
#[derive(Clone)]
pub(crate) struct ConnectLayer;

impl<S> Layer<S> for ConnectLayer {
    type Service = ConnectService<S>;

    fn layer(&self, inner: S) -> Self::Service {
        ConnectService(inner)
    }
}

#[derive(Clone)]
pub(crate) struct ConnectService<S>(S);

impl<S, R> Service<R> for ConnectService<S>
where
    S: Service<R>,
    S::Future: Send + 'static,
    S::Response: Send + 'static,
    S::Error: Send + 'static,
{
    type Response = S::Response;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<S::Response, S::Error>> + Send>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.0.poll_ready(cx)
    }

    fn call(&mut self, req: R) -> Self::Future {
        let flag = CONNECTING.try_with(Arc::clone).ok();
        if let Some(f) = &flag {
            f.store(true, Ordering::Relaxed);
        }
        let connect = self.0.call(req);
        Box::pin(async move {
            let out = connect.await;
            if let Some(f) = &flag {
                f.store(false, Ordering::Relaxed);
            }
            out
        })
    }
}
