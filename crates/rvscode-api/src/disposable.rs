//! `Disposable`：以回调表达释放；`Disposable::from` 汇总多个可释放对象。

use std::cell::RefCell;
use std::rc::Rc;

pub trait DisposableLike {
    fn dispose(&mut self);
}

impl<F: FnMut()> DisposableLike for F {
    fn dispose(&mut self) {
        self();
    }
}

struct Inner {
    disposed: bool,
    call_on_dispose: Option<Box<dyn FnMut()>>,
}

pub struct Disposable {
    inner: Rc<RefCell<Inner>>,
}

impl Disposable {
    pub fn new<F: FnMut() + 'static>(call_on_dispose: F) -> Self {
        Disposable {
            inner: Rc::new(RefCell::new(Inner { disposed: false, call_on_dispose: Some(Box::new(call_on_dispose)) })),
        }
    }

    pub fn noop() -> Self {
        Disposable::new(|| {})
    }

    /// 等价 `Disposable.from(...disposableLikes)`：返回一个总闸，调用一次即释放全部成员。
    pub fn from<F: FnMut() + 'static>(items: Vec<F>) -> Self {
        let items: Vec<Box<dyn FnMut()>> = items.into_iter().map(|f| Box::new(f) as Box<dyn FnMut()>).collect();
        let items = RefCell::new(Some(items));
        Disposable::new(move || {
            if let Some(list) = items.borrow_mut().take() {
                for mut f in list {
                    f();
                }
            }
        })
    }

    /// 幂等：仅首次调用执行回调。
    pub fn dispose(&self) -> bool {
        let mut g = self.inner.borrow_mut();
        if g.disposed {
            return false;
        }
        g.disposed = true;
        let mut cb = g.call_on_dispose.take();
        drop(g);
        if let Some(ref mut f) = cb {
            f();
        }
        true
    }

    pub fn is_disposed(&self) -> bool {
        self.inner.borrow().disposed
    }
}
