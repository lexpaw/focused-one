//! 系统托盘管理
//!
//! 创建托盘图标和右键菜单，提供最小化/退出/切换穿透等操作入口。

use tray_icon::{
    menu::{CheckMenuItem, Menu, MenuEvent, MenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

/// 托盘菜单操作
#[derive(Debug, Clone)]
pub enum TrayAction {
    /// 切换鼠标穿透
    TogglePassThrough,
    /// 打开/恢复窗口
    ShowWindow,
    /// 退出应用
    Quit,
}

/// 系统托盘
pub struct SystemTray {
    _tray_icon: TrayIcon,
    pass_through_item: CheckMenuItem,
    pass_through_item_id: tray_icon::menu::MenuId,
    show_window_item_id: tray_icon::menu::MenuId,
    quit_item_id: tray_icon::menu::MenuId,
}

impl SystemTray {
    /// 创建系统托盘
    ///
    /// `icon_data` 为 RGBA 像素数据，`width` 和 `height` 为图标尺寸。
    pub fn new(
        icon_data: &[u8],
        width: u32,
        height: u32,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let icon = Icon::from_rgba(icon_data.to_vec(), width, height)
            .map_err(|e| format!("托盘图标创建失败: {e:?}"))?;

        let pass_through_item = CheckMenuItem::new("鼠标穿透", true, true, None);
        let show_item = MenuItem::new("显示窗口", true, None);
        let separator = MenuItem::new("—", false, None);
        let quit_item = MenuItem::new("退出", true, None);

        let pass_through_item_id = pass_through_item.id().clone();
        let show_window_item_id = show_item.id().clone();
        let quit_item_id = quit_item.id().clone();

        let menu = Menu::new();
        menu.append(&pass_through_item)
            .map_err(|e| format!("菜单项追加失败: {e:?}"))?;
        menu.append(&show_item)
            .map_err(|e| format!("菜单项追加失败: {e:?}"))?;
        menu.append(&separator)
            .map_err(|e| format!("菜单项追加失败: {e:?}"))?;
        menu.append(&quit_item)
            .map_err(|e| format!("菜单项追加失败: {e:?}"))?;

        let tray_icon = TrayIconBuilder::new()
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .with_tooltip("Focused One")
            .build()
            .map_err(|e| format!("托盘构建失败: {e:?}"))?;

        Ok(Self {
            _tray_icon: tray_icon,
            pass_through_item,
            pass_through_item_id,
            show_window_item_id,
            quit_item_id,
        })
    }

    /// 设置「鼠标穿透」菜单项的勾选状态
    pub fn set_pass_through_checked(&self, checked: bool) {
        self.pass_through_item.set_checked(checked);
    }

    /// 处理托盘菜单事件，返回对应的操作
    pub fn handle_event(&self, event: &MenuEvent) -> Option<TrayAction> {
        if event.id == self.pass_through_item_id {
            Some(TrayAction::TogglePassThrough)
        } else if event.id == self.show_window_item_id {
            Some(TrayAction::ShowWindow)
        } else if event.id == self.quit_item_id {
            Some(TrayAction::Quit)
        } else {
            None
        }
    }
}

/// 生成默认托盘图标（32x32 RGBA 像素数据）
///
/// 绘制一个 indigo 色 (#6366f1) 的圆形图标，带 1px 抗锯齿边缘。
pub fn generate_default_icon() -> Vec<u8> {
    let size: u32 = 32;
    let len = (size * size * 4) as usize;
    let mut pixels = vec![0u8; len];
    let cx = size as f32 / 2.0;
    let cy = size as f32 / 2.0;
    let r = 13.5f32;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist > r + 1.0 {
                continue;
            }
            let alpha: u8 = if dist > r - 1.0 {
                ((r + 1.0 - dist) * 255.0).clamp(0.0, 255.0) as u8
            } else {
                255
            };
            let idx = ((y * size + x) * 4) as usize;
            pixels[idx] = 99;      // R
            pixels[idx + 1] = 102; // G
            pixels[idx + 2] = 241; // B  (#6366f1 indigo)
            pixels[idx + 3] = alpha;
        }
    }

    pixels
}

