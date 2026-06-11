//! macOS 平台实现
//!
//! 使用 `objc2` 调用 Cocoa API 实现：
//! - 鼠标穿透 (`setIgnoresMouseEvents:`)
//! - 透明背景 (`NSColor clearColor`)

use super::{AnchorPosition, PlatformExt};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2_app_kit::{NSColor, NSWindow};
use objc2_foundation::NSObject;
use raw_window_handle::RawWindowHandle;

pub struct MacOSPlatform {
    ns_window: Retained<NSWindow>,
}

impl MacOSPlatform {
    /// 从 RawWindowHandle 创建平台实例
    ///
    /// # Safety
    /// `handle` 必须是有效的 macOS NSWindow 指针。
    pub unsafe fn new(handle: &RawWindowHandle) -> Option<Self> {
        match handle {
            RawWindowHandle::AppKit(app_kit) => {
                let ns_view_ptr = app_kit.ns_view.as_ptr() as *mut NSObject;
                // 从 NSView 上溯获取 NSWindow
                let ns_window: Retained<NSWindow> = unsafe { msg_send![ns_view_ptr, window] };
                Some(Self { ns_window })
            }
            _ => None,
        }
    }
}

impl PlatformExt for MacOSPlatform {
    fn set_mouse_pass_through(&self, enabled: bool) {
        unsafe {
            let _: () = msg_send![&self.ns_window, setIgnoresMouseEvents: enabled];
        }
    }

    fn set_transparent_background(&self) {
        unsafe {
            let _: () = msg_send![&self.ns_window, setOpaque: false];
            let color = NSColor::clearColor();
            let _: () = msg_send![&self.ns_window, setBackgroundColor: &*color];
        }
    }

    fn anchor_to_monitor(&self, _monitor_index: usize, _position: AnchorPosition) {
        // TODO: 通过 NSScreen.screens 定位
    }
}
