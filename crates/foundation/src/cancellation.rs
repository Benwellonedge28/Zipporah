use crate::{error::FoundationError::*, result::Result};
use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
};
struct State {
    cancelled: bool,
    limit: usize,
    next: u64,
    waiters: HashMap<u64, Waker>,
}
pub struct CancellationSource(Arc<Mutex<State>>);
#[derive(Clone)]
pub struct CancellationToken(Arc<Mutex<State>>);
impl CancellationSource {
    pub fn new(waiter_limit: usize) -> Self {
        Self(Arc::new(Mutex::new(State {
            cancelled: false,
            limit: waiter_limit,
            next: 0,
            waiters: HashMap::new(),
        })))
    }
    pub fn token(&self) -> CancellationToken {
        CancellationToken(self.0.clone())
    }
    pub fn cancel(&self) -> Result<bool> {
        let detached = {
            let mut state = self.0.lock().map_err(|_| SynchronizationFailed)?;
            if state.cancelled {
                return Ok(false);
            }
            state.cancelled = true;
            std::mem::take(&mut state.waiters)
        };
        for w in detached.into_values() {
            w.wake()
        }
        Ok(true)
    }
}
impl CancellationToken {
    pub fn is_cancelled(&self) -> Result<bool> {
        self.0
            .lock()
            .map(|s| s.cancelled)
            .map_err(|_| SynchronizationFailed)
    }
    pub fn cancelled(&self) -> Pin<Box<dyn Future<Output = Result<()>> + Send + '_>> {
        Box::pin(Wait {
            token: self,
            id: None,
            done: None,
        })
    }
}
struct Wait<'a> {
    token: &'a CancellationToken,
    id: Option<u64>,
    done: Option<Result<()>>,
}
impl Future for Wait<'_> {
    type Output = Result<()>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if let Some(done) = this.done {
            return Poll::Ready(done);
        }
        let waker = cx.waker().clone();
        // The replacement and rejected wakers may re-enter token observation on drop.
        let result = (|| {
            let mut state = this.token.0.lock().map_err(|_| SynchronizationFailed)?;
            if state.cancelled {
                this.id = None;
                return Ok(None);
            }
            let id = match this.id {
                Some(id) => id,
                None => {
                    if state.waiters.len() >= state.limit {
                        return Err(ObserverLimit);
                    }
                    let id = state.next.checked_add(1).ok_or(QuantityOverflow)?;
                    state.waiters.try_reserve(1).map_err(|_| AllocationFailed)?;
                    state.next = id;
                    this.id = Some(id);
                    id
                }
            };
            Ok(Some(state.waiters.insert(id, waker)))
        })();
        let done = match result {
            Ok(Some(displaced)) => {
                drop(displaced);
                return Poll::Pending;
            }
            Ok(None) => Ok(()),
            Err(e) => Err(e),
        };
        this.done = Some(done);
        Poll::Ready(done)
    }
}
impl Drop for Wait<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            let removed = self
                .token
                .0
                .lock()
                .ok()
                .and_then(|mut s| s.waiters.remove(&id));
            drop(removed)
        }
    }
}
