//! Windows 平台实现
//!
//! 使用 `windows` crate 调用 Win32 API 实现：
//! - 鼠标穿透 (`WS_EX_TRANSPARENT`)
//! - 透明背景 (`DwmExtendFrameIntoClientArea`)

use super::{AnchorPosition, PlatformExt};
use log::warn;
use raw_window_handle::RawWindowHandle;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_EX_LAYERED,
    WS_EX_TRANSPARENT,
};

pub struct WindowsPlatform {
    hwnd: HWND,
}

impl WindowsPlatform {
    /// 从 RawWindowHandle 创建平台实例
    ///
    /// # Safety
    /// `handle` 必须是有效的 Windows HWND。
    pub unsafe fn new(handle: &RawWindowHandle) -> Option<Self> {
        match handle {
            RawWindowHandle::Win32(win32) => Some(Self {
                hwnd: HWND(win32.hwnd.get() as *mut _),
            }),
            _ => None,
        }
    }
}

impl PlatformExt for WindowsPlatform {
    fn set_mouse_pass_through(&self, enabled: bool) {
        unsafe {
            let mut ex_style = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);

            if enabled {
                // 穿透模式：WS_EX_TRANSPARENT 让鼠标事件穿透到下层窗口
                // WS_EX_LAYERED 与之配合完成逐像素 alpha 合成
                ex_style |= WS_EX_TRANSPARENT.0 as isize | WS_EX_LAYERED.0 as isize;
            } else {
                // 正常模式：同时移除两个标志，恢复 winit 原始窗口状态
                // WS_EX_LAYERED 会改变 DWM 对窗口的合成方式，
                // 导致任务栏缩略图的最大化/最小化/关闭按钮失效
                ex_style &= !WS_EX_TRANSPARENT.0 as isize;
                ex_style &= !WS_EX_LAYERED.0 as isize;
            }

            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, ex_style);

            // SetWindowLongPtrW 修改扩展样式后必须调用 SetWindowPos
            // SWP_FRAMECHANGED 强制系统重算窗口非客户区，使变更立即生效
            let _ = SetWindowPos(
                self.hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED | SWP_NOACTIVATE,
            );
        }
    }

    fn set_transparent_background(&self) {
        // 通过 DWM 扩展窗口框架到客户区实现全透明
        unsafe {
            let margins = windows::Win32::UI::Controls::MARGINS {
                cxLeftWidth: -1,
                cxRightWidth: -1,
                cyTopHeight: -1,
                cyBottomHeight: -1,
            };

            if let Err(e) = windows::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea(
                self.hwnd,
                &margins,
            ) {
                warn!("DwmExtendFrameIntoClientArea 失败: {e:?}");
            }
        }
    }

    fn anchor_to_monitor(&self, _monitor_index: usize, _position: AnchorPosition) {
        // TODO: 通过 EnumDisplayMonitors / GetMonitorInfo 定位
    }
}
