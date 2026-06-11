//! 窗口创建与管理
//!
//! 封装 winit 窗口的创建流程，包括无边框、置顶、透明背景等设置。

use log::warn;
use raw_window_handle::HasWindowHandle;
use winit::{
    dpi::LogicalPosition,
    window::{Window, WindowAttributes, WindowLevel},
};

/// 窗口配置
#[derive(Debug, Clone)]
pub struct WindowConfig {
    /// 窗口逻辑宽度
    pub width: f64,
    /// 窗口逻辑高度
    pub height: f64,
    /// 初始位置 (逻辑坐标)
    pub position: Option<LogicalPosition<f64>>,
    /// 是否无边框
    pub undecorated: bool,
    /// 是否始终置顶
    pub always_on_top: bool,
    /// 是否透明
    pub transparent: bool,
    /// 是否鼠标穿透
    pub mouse_pass_through: bool,
    /// 目标显示器索引 (None = 主显示器)
    #[allow(dead_code)]
    pub target_monitor: Option<usize>,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            width: 400.0,
            height: 600.0,
            position: None,
            undecorated: true,
            always_on_top: true,
            transparent: true,
            mouse_pass_through: true,
            target_monitor: None,
        }
    }
}

/// 依据配置构造 WindowAttributes
pub fn build_window_attributes(config: &WindowConfig) -> WindowAttributes {
    let mut attrs = Window::default_attributes()
        .with_title("Focused One")
        .with_inner_size(winit::dpi::LogicalSize::new(config.width, config.height))
        .with_decorations(!config.undecorated)
        .with_transparent(config.transparent);

    if config.always_on_top {
        attrs = attrs.with_window_level(WindowLevel::AlwaysOnTop);
    }

    if let Some(pos) = config.position {
        attrs = attrs.with_position(pos);
    }

    attrs
}

/// 在窗口创建后应用平台扩展（透明背景、鼠标穿透）
///
/// 调用平台 API 对 winit 窗口做进一步配置。
/// 必须在窗口创建后立即调用，失败仅记录警告。
pub fn apply_platform_extensions(window: &Window, config: &WindowConfig) {
    let Ok(handle) = window.window_handle() else {
        warn!("无法获取窗口句柄，跳过平台扩展");
        return;
    };

    let raw = handle.as_raw();

    #[cfg(windows)]
    {
        use crate::platform::PlatformExt;
        if let Some(platform) = unsafe { crate::platform::WindowsPlatform::new(&raw) } {
            platform.set_transparent_background();
            platform.set_mouse_pass_through(config.mouse_pass_through);
        } else {
            warn!("无法创建 Windows 平台实例");
        }
    }

    #[cfg(target_os = "macos")]
    {
        use crate::platform::PlatformExt;
        if let Some(platform) = unsafe { crate::platform::MacOSPlatform::new(&raw) } {
            platform.set_transparent_background();
            platform.set_mouse_pass_through(config.mouse_pass_through);
        } else {
            warn!("无法创建 macOS 平台实例");
        }
    }
}

/// 运行中动态切换鼠标穿透状态
///
/// 与 `apply_platform_extensions` 不同，此函数仅修改穿透属性，
/// 不重新设置透明背景，适用于托盘菜单切换场景。
pub fn set_mouse_pass_through(window: &Window, enabled: bool) {
    let Ok(handle) = window.window_handle() else {
        warn!("无法获取窗口句柄，无法切换穿透");
        return;
    };

    let raw = handle.as_raw();

    #[cfg(windows)]
    {
        use crate::platform::PlatformExt;
        if let Some(platform) = unsafe { crate::platform::WindowsPlatform::new(&raw) } {
            platform.set_mouse_pass_through(enabled);
        }
    }

    #[cfg(target_os = "macos")]
    {
        use crate::platform::PlatformExt;
        if let Some(platform) = unsafe { crate::platform::MacOSPlatform::new(&raw) } {
            platform.set_mouse_pass_through(enabled);
        }
    }
}
