use std::future::Future;
use std::time::Duration;
use tokio::time::timeout;
use redgold_schema::{ErrorInfoContext, RgResult};

/// Extension trait for futures to add timeout functionality
pub trait TimeoutExt: Future + Sized {
    /// Wraps the future in a tokio timeout and maps the error to an ErrorInfo.
    /// 
    /// # Arguments
    /// 
    /// * `duration` - The maximum amount of time to wait for the future to complete
    /// 
    /// # Returns
    /// 
    /// A new future that completes with:
    /// - `Ok(T)` if the original future completes within the timeout with value `T`
    /// - `Err(ErrorInfo)` if the original future completes within the timeout with an error
    /// - `Err(ErrorInfo)` with a timeout message if the timeout elapses before the future completes
    /// 
    /// # Example
    /// 
    /// ```
    /// use tokio::time::{sleep, Duration};
    /// use crates::common_no_wasm::tokio_help::TimeoutExt;
    /// 
    /// async fn example() -> RgResult<()> {
    ///     // This will timeout after 100ms
    ///     let result = sleep(Duration::from_secs(1))
    ///         .timeout(Duration::from_millis(100))
    ///         .await?;
    ///     
    ///     Ok(())
    /// }
    /// ```
    async fn timeout(self, duration: Duration) -> RgResult<Self::Output>;
}

// Implement the TimeoutExt trait for all futures
impl<F> TimeoutExt for F where F: Future {
    async fn timeout(self, duration: Duration) -> RgResult<F::Output> {
        timeout(duration, self)
            .await
            .error_info("Operation timed out")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::time::{sleep, error::Elapsed};

    #[tokio::test]
    async fn test_timeout_success() {
        let result = async { 42 }
            .timeout(Duration::from_millis(100))
            .await;
        
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
    }

    #[tokio::test]
    async fn test_timeout_elapsed() {
        let result = sleep(Duration::from_millis(200))
            .timeout(Duration::from_millis(100))
            .await;
        
        assert!(result.is_err());
        // The error is now an ErrorInfo, not Elapsed
        let err = result.unwrap_err();
        assert!(err.message.contains("Operation timed out"));
    }
}



