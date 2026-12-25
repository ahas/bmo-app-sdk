//! One service at one base address, and the sending under its client's methods.

use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};

use reqwest::header::{AUTHORIZATION, HeaderValue};
use reqwest::{Method, RequestBuilder, Response, StatusCode, Url};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::{CallError, CallResult, ServiceCode};

/// The line said once a process when a call is made again under the fallback token.
pub struct Retried {
    said: AtomicBool,
    line: &'static str,
}

impl Retried {
    pub const fn new(line: &'static str) -> Self {
        Self {
            said: AtomicBool::new(false),
            line,
        }
    }

    fn say(&self) {
        if !self.said.swap(true, Ordering::Relaxed) {
            eprintln!("{}", self.line);
        }
    }
}

/// The calls of one service, whose error codes are `C`.
pub struct Calls<C> {
    base: Url,
    token: Option<String>,
    fallback: Option<String>,
    retried: Option<&'static Retried>,
    http: reqwest::Client,
    code: PhantomData<fn() -> C>,
}

impl<C> Clone for Calls<C> {
    fn clone(&self) -> Self {
        Self {
            base: self.base.clone(),
            token: self.token.clone(),
            fallback: self.fallback.clone(),
            retried: self.retried,
            http: self.http.clone(),
            code: PhantomData,
        }
    }
}

impl<C: ServiceCode> Calls<C> {
    /// The service at `base`, an absolute HTTP address, asked through `http` with `token` as the bearer where
    /// one is given.
    pub fn new(base: &str, token: Option<String>, http: reqwest::Client) -> Result<Self, String> {
        let base = Url::parse(base).map_err(|why| format!("{base} is not an address: {why}"))?;
        if base.cannot_be_a_base() {
            return Err(format!("{base} cannot carry a path"));
        }
        Ok(Self {
            base,
            token: token.filter(|token| !token.is_empty()),
            fallback: None,
            retried: None,
            http,
            code: PhantomData,
        })
    }

    /// The same calls, each made once more under `token` where the service answers 401 or 403 to the first.
    /// None, or an empty one, leaves a refusal to stand.
    pub fn with_fallback(
        mut self,
        token: Option<String>,
        retried: Option<&'static Retried>,
    ) -> Self {
        self.fallback = token.filter(|token| !token.is_empty());
        self.retried = retried;
        self
    }

    /// The address of a path, its segments given apart so each is escaped as one.
    pub fn url(&self, segments: &[&str]) -> Url {
        let mut url = self.base.clone();
        if let Ok(mut path) = url.path_segments_mut() {
            path.pop_if_empty().extend(segments);
        }
        url
    }

    pub fn request(&self, method: Method, segments: &[&str]) -> RequestBuilder {
        let request = self.http.request(method, self.url(segments));
        match &self.token {
            Some(token) => request.bearer_auth(token),
            None => request,
        }
    }

    /// The request sent, and once more under the fallback token where the service refuses the first.
    pub async fn sent(&self, request: RequestBuilder) -> reqwest::Result<Response> {
        let (http, first) = request.build_split();
        let first = first?;
        let again = self.fallback.as_deref().and_then(|old| {
            let mut again = first.try_clone()?;
            let mut bearer = HeaderValue::try_from(format!("Bearer {old}")).ok()?;
            bearer.set_sensitive(true);
            again.headers_mut().insert(AUTHORIZATION, bearer);
            Some(again)
        });
        let answer = http.execute(first).await?;
        match again {
            Some(again)
                if matches!(
                    answer.status(),
                    StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
                ) =>
            {
                if let Some(retried) = self.retried {
                    retried.say();
                }
                http.execute(again).await
            }
            _ => Ok(answer),
        }
    }

    pub async fn answer<T: DeserializeOwned>(&self, request: RequestBuilder) -> CallResult<T, C> {
        let answer = self.sent(request).await?;
        let status = answer.status();
        let body = answer.text().await?;
        if status.is_success() {
            return serde_json::from_str(&body).map_err(|_| CallError::Unreadable {
                status: status.as_u16(),
                body,
            });
        }
        Err(CallError::not_answered(status.as_u16(), body))
    }

    /// The bytes of a successful answer.
    pub async fn bytes(&self, request: RequestBuilder) -> CallResult<Vec<u8>, C> {
        let answer = self.sent(request).await?;
        let status = answer.status();
        if status.is_success() {
            return Ok(answer.bytes().await?.to_vec());
        }
        Err(CallError::not_answered(
            status.as_u16(),
            answer.text().await?,
        ))
    }

    /// A call whose success carries nothing to read.
    pub async fn done(&self, request: RequestBuilder) -> CallResult<(), C> {
        let answer = self.sent(request).await?;
        let status = answer.status();
        if status.is_success() {
            return Ok(());
        }
        Err(CallError::not_answered(
            status.as_u16(),
            answer.text().await?,
        ))
    }

    pub async fn get<T: DeserializeOwned>(&self, segments: &[&str]) -> CallResult<T, C> {
        self.answer(self.request(Method::GET, segments)).await
    }

    pub async fn get_query<T: DeserializeOwned>(
        &self,
        segments: &[&str],
        query: &impl Serialize,
    ) -> CallResult<T, C> {
        self.answer(self.request(Method::GET, segments).query(query))
            .await
    }

    pub async fn send<T: DeserializeOwned>(
        &self,
        method: Method,
        segments: &[&str],
        body: &impl Serialize,
    ) -> CallResult<T, C> {
        self.answer(self.request(method, segments).json(body)).await
    }
}
