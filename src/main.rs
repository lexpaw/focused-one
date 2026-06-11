//! Focused One — 桌面悬浮组件入口
//!
//! 职责：初始化日志、加载配置和数据、创建事件循环和窗口、启动托盘。

mod config;
mod notify;
mod platform;
mod render;
mod todo;
mod tray;
mod window;

use log::{error, info, warn};
use std::process;
use tray_icon::menu::MenuEvent;

fn main() {
    // 初始化日志
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    info!("Focused One 启动中...");

    // 加载配置
    let cfg = config::load().unwrap_or_else(|e| {
        error!("配置加载失败: {e}，使用默认配置");
        config::AppConfig::default()
    });

    // 加载 todo 数据
    let mut todos = todo::TodoStore::load().unwrap_or_else(|e| {
        error!("数据加载失败: {e}，使用空列表");
        todo::TodoStore::default()
    });

    // 如果无数据，添加示例条目
    if todos.items.is_empty() {
        todos.add("欢迎使用 Focused One".to_string());
        todos.add("点击托盘图标切换穿透模式".to_string());
        todos.add("窗口置顶且鼠标穿透".to_string());
    }

    let window_cfg = window::WindowConfig {
        width: cfg.width,
        height: cfg.height,
        always_on_top: true,
        undecorated: true,
        transparent: true,
        mouse_pass_through: cfg.mouse_pass_through,
        ..Default::default()
    };

    // 创建事件循环
    let event_loop = match winit::event_loop::EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            error!("无法创建事件循环: {e}");
            process::exit(1);
        }
    };

    // 构造 AppState (窗口在 resumed 回调中创建)
    let mut app = AppState {
        window: None,
        window_cfg: window_cfg.clone(),
        todos,
        tray: None,
        render: None,
        render_on_next_frame: true,
    };

    // 运行事件循环 (阻塞)
    if let Err(e) = event_loop.run_app(&mut app) {
        error!("事件循环异常退出: {e}");
    }

    info!("Focused One 已退出");
}

/// 应用全局状态
struct AppState {
    window: Option<winit::window::Window>,
    window_cfg: window::WindowConfig,
    todos: todo::TodoStore,
    tray: Option<tray::SystemTray>,
    render: Option<render::engine::RenderEngine>,
    render_on_next_frame: bool,
}

impl winit::application::ApplicationHandler for AppState {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        // 在首次 resumed 时创建窗口 (winit 0.30 推荐模式)
        if self.window.is_none() {
            let attrs = window::build_window_attributes(&self.window_cfg);
            match event_loop.create_window(attrs) {
                Ok(w) => {
                    // 应用平台扩展：透明背景 + 鼠标穿透
                    window::apply_platform_extensions(&w, &self.window_cfg);

                    // 初始化渲染引擎
                    self.render = Some(render::engine::RenderEngine::new());

                    self.window = Some(w);

                    // 创建系统托盘
                    self.init_tray();
                }
                Err(e) => {
                    log::error!("无法创建窗口: {e}");
                    event_loop.exit();
                }
            }
        }
    }

    fn window_event(
        &mut self,
        _event_loop: &winit::event_loop::ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    ) {
        match event {
            winit::event::WindowEvent::CloseRequested => {
                // 关闭窗口时隐藏到系统托盘，不退出程序
                if let Err(e) = self.todos.save() {
                    log::warn!("保存 todo 数据失败: {e}");
                }
                if let Some(window) = &self.window {
                    window.set_visible(false);
                }
                info!("窗口已隐藏到系统托盘");
            }

            winit::event::WindowEvent::RedrawRequested => {
                if let (Some(window), Some(render)) =
                    (self.window.as_ref(), self.render.as_mut())
                {
                    let size = window.inner_size();
                    let items: Vec<String> = self
                        .todos
                        .items
                        .iter()
                        .map(|item| {
                            let prefix = if item.completed { "[✓]" } else { "[ ]" };
                            format!("{} {}", prefix, item.content)
                        })
                        .collect();
                    let item_refs: Vec<&str> = items.iter().map(|s| s.as_str()).collect();

                    render.render_frame(
                        window,
                        size,
                        &item_refs,
                        self.window_cfg.mouse_pass_through,
                    );

                    // 请求下一帧
                    window.request_redraw();
                }
            }

            winit::event::WindowEvent::ScaleFactorChanged {
                scale_factor,
                mut inner_size_writer,
            } => {
                log::debug!("DPI 变化: {scale_factor}");
                // winit 0.30 需要手动通知新尺寸
                if let Some(window) = self.window.as_ref() {
                    let _ = inner_size_writer.request_inner_size(window.inner_size());
                    window.request_redraw();
                }
            }

            winit::event::WindowEvent::Resized(_new_size) => {
                if let Some(window) = self.window.as_ref() {
                    window.request_redraw();
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        // 轮询系统托盘菜单事件
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            // 先提取 action，避免对 self.tray 的长借
            let action = self
                .tray
                .as_ref()
                .and_then(|t| t.handle_event(&event));

            match action {
                Some(tray::TrayAction::TogglePassThrough) => {
                    self.window_cfg.mouse_pass_through =
                        !self.window_cfg.mouse_pass_through;
                    if let Some(window) = &self.window {
                        window::set_mouse_pass_through(
                            window,
                            self.window_cfg.mouse_pass_through,
                        );
                    }
                    // 更新菜单勾选状态
                    if let Some(tray) = &self.tray {
                        tray.set_pass_through_checked(
                            self.window_cfg.mouse_pass_through,
                        );
                    }
                    info!(
                        "鼠标穿透: {}",
                        if self.window_cfg.mouse_pass_through {
                            "开"
                        } else {
                            "关"
                        }
                    );
                }
                Some(tray::TrayAction::ShowWindow) => {
                    if let Some(window) = &self.window {
                        window.set_visible(true);
                        let _ = window.focus_window();
                        window.request_redraw();
                    }
                }
                Some(tray::TrayAction::Quit) => {
                    if let Err(e) = self.todos.save() {
                        warn!("保存 todo 数据失败: {e}");
                    }
                    event_loop.exit();
                    return;
                }
                None => {}
            }
        }

        // 在事件循环空闲前请求重绘，确保持续渲染
        if self.render_on_next_frame {
            if let Some(window) = self.window.as_ref() {
                window.request_redraw();
            }
            self.render_on_next_frame = false;
        }
    }
}

impl AppState {
    /// 初始化系统托盘
    fn init_tray(&mut self) {
        let icon_data = tray::generate_default_icon();
        match tray::SystemTray::new(&icon_data, 32, 32) {
            Ok(t) => {
                // 设置初始勾选状态（和 window_cfg 一致）
                t.set_pass_through_checked(self.window_cfg.mouse_pass_through);
                info!("系统托盘已创建");
                self.tray = Some(t);
            }
            Err(e) => {
                warn!("系统托盘创建失败: {e}");
            }
        }
    }
}
