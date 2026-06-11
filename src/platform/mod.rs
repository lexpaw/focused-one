//! 平台抽象层
//!
//! 定义 `PlatformExt` trait，封装 Windows 和 macOS 之间的差异。
//! 实际实现在 `windows.rs` 和 `macos.rs` 中，通过条件编译引入。

/// 平台扩展能力
///
/// 提供 winit 未直接封装的平台特定窗口操作，如鼠标穿透、透明背景等。
pub trait PlatformExt {
    /// 设置窗口鼠标穿透模式
    ///
    /// 穿透模式下，鼠标事件将直接传递给下层窗口。
    fn set_mouse_pass_through(&self, enabled: bool);

    /// 设置窗口背景透明
    ///
    /// 使窗口背景完全透明，仅渲染内容可见。
    fn set_transparent_background(&self);

    /// 将窗口锚定到指定显示器的指定位置
    #[allow(dead_code)]
    fn anchor_to_monitor(&self, monitor_index: usize, position: AnchorPosition);
}

/// 显示器中的锚定位置
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub enum AnchorPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::WindowsPlatform;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use self::macos::MacOSPlatform;
