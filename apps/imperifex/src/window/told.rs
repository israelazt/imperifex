//! What other threads tell the window.

use std::sync::Arc;

use imperifex_domain::ports::Wake;
use winit::event_loop::EventLoop;

#[derive(Debug, Clone, Copy)]
pub enum Told {
    ThemeChanged,
    /// The shell wrote something, or it is gone.
    ShellSpoke,
    /// The changes of a repository were counted.
    ChangesCounted,
}

/// What another thread calls to tell the window `told`.
pub fn telling(events: &EventLoop<Told>, told: Told) -> Wake {
    let proxy = events.create_proxy();
    Arc::new(move || {
        // It only fails once the loop is over: nobody is left to tell.
        let _ = proxy.send_event(told);
    })
}
