//! The pause between two attempts of a commit that lost a race.
//!
//! A deployed process sleeps the thread. A simulator that runs the real `execute` under virtual
//! time installs a hook on the thread that runs the request, so the pause passes in virtual time
//! and the retry schedule is the one the code computes (crates/contention-lab). Nothing in a
//! deployed process installs a hook.

use std::cell::RefCell;
use std::time::Duration;

type Hook = Box<dyn Fn(Duration)>;

thread_local! {
    static HOOK: RefCell<Option<Hook>> = const { RefCell::new(None) };
}

/// Pause the calling thread for `duration`: through the thread's hook when one is installed,
/// otherwise by sleeping.
pub fn pause(duration: Duration) {
    let hooked = HOOK.with(|hook| match hook.borrow().as_ref() {
        Some(hook) => {
            hook(duration);
            true
        }
        None => false,
    });
    if !hooked {
        std::thread::sleep(duration);
    }
}

/// Install `hook` as the pause of the calling thread, replacing any earlier one.
pub fn install_on_this_thread(hook: impl Fn(Duration) + 'static) {
    HOOK.with(|slot| *slot.borrow_mut() = Some(Box::new(hook)));
}
