//! 系统通知封装
//!
//! 封装 `notify-rust`，提供统一的平台原生通知接口。

use notify_rust::Notification;

/// 发送一条系统通知
///
/// 在 Windows 上调用 Toast 通知，在 macOS 上调用 Notification Center。
#[allow(dead_code)]
pub fn send(title: &str, body: &str) {
    let result = Notification::new()
        .appname("Focused One")
        .summary(title)
        .body(body)
        .show();

    if let Err(e) = result {
        log::warn!("系统通知发送失败: {e}");
    }
}

/// 发送一条带超时的通知
#[allow(dead_code)]
pub fn send_with_timeout(title: &str, body: &str, timeout_ms: i32) {
    let result = Notification::new()
        .appname("Focused One")
        .summary(title)
        .body(body)
        .timeout(timeout_ms)
        .show();

    if let Err(e) = result {
        log::warn!("系统通知发送失败: {e}");
    }
}
