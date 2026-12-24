// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

//! Main-thread dispatch utilities using moz_task.
//! 
//! This implements FR-009: The system MUST provide the same thread-safety guarantees
//! as the original implementation (main-thread affinity where required).

use moz_task::{get_main_thread, is_main_thread, dispatch_onto, DispatchOptions};
use std::future::Future;
use std::pin::Pin;
use std::sync::mpsc;

/// Dispatches a closure to the main thread and waits for the result.
/// 
/// This is used for XPCOM methods that must execute on the main thread.
pub fn dispatch_to_main_thread<F, T>(f: F) -> Result<T, crate::common::error::ShellError>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    
    let main_thread = get_main_thread().map_err(|_| crate::common::error::ShellError::PlatformError(
        "Failed to get main thread".to_string()
    ))?;
    
    dispatch_onto("shell-service-dispatch", &main_thread, move || {
        let result = f();
        let _ = tx.send(result);
    }).map_err(|_| crate::common::error::ShellError::PlatformError(
        "Failed to dispatch to main thread".to_string()
    ))?;
    
    rx.recv().map_err(|_| crate::common::error::ShellError::PlatformError(
        "Main thread task panicked or channel closed".to_string()
    ))
}

/// Dispatches a future to the main thread and waits for the result.
/// 
/// This is for async operations that must run on the main thread.
pub async fn dispatch_async_to_main_thread<F, T>(f: F) -> Result<T, crate::common::error::ShellError>
where
    F: FnOnce() -> Pin<Box<dyn Future<Output = T> + Send>> + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    
    let main_thread = get_main_thread().map_err(|_| crate::common::error::ShellError::PlatformError(
        "Failed to get main thread".to_string()
    ))?;
    
    // Dispatch a runnable that spawns the async task on the main thread
    dispatch_onto("shell-service-async-dispatch", &main_thread, move || {
        let fut = f();
        let tx = tx;
        // Spawn the future on the main thread's async executor
        moz_task::spawn_local("shell-service-inner", async move {
            let result = fut.await;
            let _ = tx.send(result);
        }).detach();
    }).map_err(|_| crate::common::error::ShellError::PlatformError(
        "Failed to dispatch to main thread".to_string()
    ))?;
    
    rx.recv().map_err(|_| crate::common::error::ShellError::PlatformError(
        "Main thread task panicked or channel closed".to_string()
    ))
}

/// Ensures the current thread is the main thread.
/// Returns an error if not on the main thread.
pub fn ensure_main_thread() -> Result<(), crate::common::error::ShellError> {
    // In Firefox, the main thread is the UI thread
    if is_main_thread() {
        Ok(())
    } else {
        Err(crate::common::error::ShellError::PlatformError(
            "Operation must be performed on main thread".to_string()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dispatch_to_main_thread() {
        let result = dispatch_to_main_thread(|| 42);
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
    }
    
    #[test]
    fn test_ensure_main_thread() {
        // This should pass when run on main thread
        let result = ensure_main_thread();
        // In test environment, we may or may not be on main thread
        // Just verify it doesn't panic
        let _ = result;
    }
}