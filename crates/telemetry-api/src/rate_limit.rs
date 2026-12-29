use axum::{
    Json,
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    middleware::Next,
    response::{IntoResponse, Response},
};
use std::{
    collections::HashMap,
    net::{IpAddr, SocketAddr},
    sync::Mutex,
    time::{Duration, Instant},
};
use telemetry_core::ApiError;

use crate::AppState;

#[derive(Debug)]
struct WindowState {
    window_start: Instant,
    count: u32,
}

#[derive(Debug)]
pub struct RateLimiter {
    inner: Mutex<HashMap<IpAddr, WindowState>>,
    window: Duration,
    base_limit_per_minute: u32,
    adaptive: bool,
    // 自适应：全局窗口计数
    global: Mutex<WindowState>,
}

impl RateLimiter {
    pub fn new(base_limit_per_minute: u32, adaptive: bool) -> Self {
        let now = Instant::now();
        Self {
            inner: Mutex::new(HashMap::new()),
            window: Duration::from_secs(60),
            base_limit_per_minute: base_limit_per_minute.max(1),
            adaptive,
            global: Mutex::new(WindowState {
                window_start: now,
                count: 0,
            }),
        }
    }

    fn effective_limit(&self) -> u32 {
        if !self.adaptive {
            return self.base_limit_per_minute;
        }
        let mut g = self.global.lock().expect("rate limiter poisoned");
        let now = Instant::now();
        if now.duration_since(g.window_start) >= self.window {
            g.window_start = now;
            g.count = 0;
        }
        // 简单自适应策略：全局压力升高时收紧单 IP 限额（不低于 10）
        let base = self.base_limit_per_minute;
        let load = g.count;
        if load > base.saturating_mul(20) {
            (base / 4).max(10)
        } else if load > base.saturating_mul(10) {
            (base / 2).max(10)
        } else {
            base
        }
    }

    fn bump_global(&self) {
        let mut g = self.global.lock().expect("rate limiter poisoned");
        let now = Instant::now();
        if now.duration_since(g.window_start) >= self.window {
            g.window_start = now;
            g.count = 0;
        }
        g.count = g.count.saturating_add(1);
    }

    pub fn check(&self, ip: IpAddr) -> Result<(), u32> {
        self.bump_global();
        let limit = self.effective_limit();
        let mut map = self.inner.lock().expect("rate limiter poisoned");
        let now = Instant::now();
        let entry = map.entry(ip).or_insert(WindowState {
            window_start: now,
            count: 0,
        });
        if now.duration_since(entry.window_start) >= self.window {
            entry.window_start = now;
            entry.count = 0;
        }
        if entry.count >= limit {
            return Err(limit);
        }
        entry.count += 1;
        Ok(())
    }
}

pub async fn rate_limit_middleware(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    // 仅对遥测写入接口限流（状态/策略/文档不限制）
    let path = req.uri().path().to_string();
    if !path.starts_with("/v1/telemetry/") {
        return next.run(req).await;
    }

    let ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ci| ci.0.ip())
        .unwrap_or(IpAddr::from([127, 0, 0, 1]));

    if let Err(limit) = state.rate_limiter.check(ip) {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(ApiError {
                error: "rate_limited".to_string(),
                message: format!("请求过于频繁，请稍后重试（当前限制 {limit}/分钟）"),
            }),
        )
            .into_response();
    }

    next.run(req).await
}
