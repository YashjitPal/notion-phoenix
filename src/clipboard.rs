//! Native tests exercise the same copy and paste commands without touching the desktop clipboard.
use gpui::{App, ClipboardItem};

#[cfg(not(test))]
pub fn write(cx: &App, item: ClipboardItem) {
    cx.write_to_clipboard(item);
}
#[cfg(not(test))]
pub fn read(cx: &App) -> Option<ClipboardItem> {
    cx.read_from_clipboard()
}

#[cfg(test)]
thread_local! {
    static LOCAL: std::cell::RefCell<Option<ClipboardItem>> = const { std::cell::RefCell::new(None) };
}
#[cfg(test)]
pub fn write(_: &App, item: ClipboardItem) {
    LOCAL.set(Some(item));
}
#[cfg(test)]
pub fn read(_: &App) -> Option<ClipboardItem> {
    LOCAL.with_borrow(Clone::clone)
}
