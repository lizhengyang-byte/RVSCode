//! `CancellationToken` 与 `CancellationTokenSource`。

use crate::disposable::Disposable;
use crate::event::{Event, EventEmitter};
use std::cell::RefCell;
use std::rc::Rc;

struct TokenState {
    cancelled: bool,
    emitter: EventEmitter<bool>,
}

#[derive(Clone)]
pub struct CancellationToken {
    state: Rc<RefCell<TokenState>>,
}

impl CancellationToken {
    pub fn new() -> Self {
        CancellationToken {
            state: Rc::new(RefCell::new(TokenState { cancelled: false, emitter: EventEmitter::new() })),
        }
    }

    pub fn is_cancellation_requested(&self) -> bool {
        self.state.borrow().cancelled
    }

    /// 等价 `onCancellationRequested(listener)`；若已取消则立即触发。
    pub fn on_cancellation_requested<F: Fn(bool) + 'static>(&self, listener: F) -> Disposable {
        if self.is_cancellation_requested() {
            listener(true);
            return Disposable::noop();
        }
        let ev: Event<bool> = self.state.borrow().emitter.event();
        ev.listen(move |_: &bool| listener(true))
    }
}

impl Default for CancellationToken {
    fn default() -> Self {
        Self::new()
    }
}

pub struct CancellationTokenSource {
    token: CancellationToken,
}

impl Default for CancellationTokenSource {
    fn default() -> Self {
        Self::new()
    }
}

impl CancellationTokenSource {
    pub fn new() -> Self {
        CancellationTokenSource { token: CancellationToken::new() }
    }

    pub fn token(&self) -> CancellationToken {
        self.token.clone()
    }

    pub fn cancel(&self) {
        let mut s = self.token.state.borrow_mut();
        if s.cancelled {
            return;
        }
        s.cancelled = true;
        drop(s);
        self.token.state.borrow().emitter.fire(true);
    }

    pub fn dispose(&self) {
        self.token.state.borrow().emitter.dispose();
    }

    pub fn is_disposed(&self) -> bool {
        self.token.state.borrow().emitter.event().is_empty()
    }
}
