//! `EventEmitter<T>` 与 `Event<T>`：监听注册返回 `Disposable`，可移除监听；`dispose` 清空。

use crate::disposable::Disposable;
use std::cell::RefCell;
use std::rc::Rc;

type Listener<T> = Box<dyn Fn(&T)>;

pub struct Event<T> {
    listeners: Rc<RefCell<Vec<(usize, Listener<T>)>>>,
    next_id: Rc<RefCell<usize>>,
}

impl<T> Clone for Event<T> {
    fn clone(&self) -> Self {
        Event { listeners: self.listeners.clone(), next_id: self.next_id.clone() }
    }
}

impl<T: 'static> Event<T> {
    /// 等价 `event(listener, thisArgs?, disposables?)`：返回可移除该监听的 Disposable。
    pub fn listen<F: Fn(&T) + 'static>(&self, listener: F) -> Disposable {
        let id = {
            let mut n = self.next_id.borrow_mut();
            *n += 1;
            *n
        };
        self.listeners.borrow_mut().push((id, Box::new(listener)));
        let ls = self.listeners.clone();
        Disposable::new(move || {
            ls.borrow_mut().retain(|(i, _)| *i != id);
        })
    }

    pub fn len(&self) -> usize {
        self.listeners.borrow().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

pub struct EventEmitter<T> {
    event: Event<T>,
}

impl<T: 'static> Default for EventEmitter<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: 'static> EventEmitter<T> {
    pub fn new() -> Self {
        EventEmitter {
            event: Event { listeners: Rc::new(RefCell::new(Vec::new())), next_id: Rc::new(RefCell::new(0)) },
        }
    }

    pub fn event(&self) -> Event<T> {
        self.event.clone()
    }

    pub fn fire(&self, data: T) {
        let ls = self.event.listeners.borrow();
        for (_, f) in ls.iter() {
            f(&data);
        }
    }

    /// 清空全部监听（对应 `dispose()`）。
    pub fn dispose(&self) {
        self.event.listeners.borrow_mut().clear();
    }
}
