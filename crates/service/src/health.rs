//! The health verb's checks, which the deployment asks until they answer ready.

use std::time::Duration;

use crate::BoxError;

/// How long one request of a check may take before the check says the service is not answering.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);

/// Answers `Ok` once the service at the health address answers it with 2xx.
pub async fn check(health_url: &str) -> Result<(), BoxError> {
    asked(health_url, None).await
}

/// The same for a service that answers its health to a unit's key alone: `key` is the bearer the check asks with,
/// the key of the unit the service's own declaration lets read it.
pub async fn check_as(health_url: &str, key: &str) -> Result<(), BoxError> {
    asked(health_url, Some(key)).await
}

/// Answers `Ok` once the service answers its health address and the root page of that
/// address's site with 2xx. The root page travels the whole front door: where an
/// application's pages render behind a page server of its own, a service that answers health
/// but cannot hand a page on fails this check, which is what the deployment is waiting to learn.
pub async fn check_site(health_url: &str) -> Result<(), BoxError> {
    asked(health_url, None).await?;
    let root = reqwest::Url::parse(health_url)?.join("/")?;
    asked(root.as_str(), None).await
}

async fn asked(url: &str, key: Option<&str>) -> Result<(), BoxError> {
    let client = reqwest::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .build()?;
    let request = client.get(url);
    let request = match key {
        Some(key) => request.bearer_auth(key),
        None => request,
    };
    request.send().await?.error_for_status()?;
    Ok(())
}
