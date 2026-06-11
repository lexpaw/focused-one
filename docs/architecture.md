# Focused One — 技术选型与架构文档

## 项目概述

**Focused One** 是一款桌面悬浮组件，提供可自定义的浮动信息显示（如 todo list），支持 Windows 和 macOS 双平台。

---

## 核心功能需求

| 编号 | 需求 | 说明 |
|------|------|------|
| R1 | 无边框窗口 | 无标题栏和边框装饰 |
| R2 | 透明背景 | 窗口背景透明，仅显示内容 |
| R3 | 始终置顶 | 窗口固定在最前，不被其他窗口遮挡 |
| R4 | 鼠标穿透 | 鼠标事件可穿透到下层窗口（可切换） |
| R5 | 系统托盘 | 托盘图标 + 右键菜单 |
| R6 | 开机启动 | 用户登录后自动启动 |
| R7 | 多显示器定位 | 支持在多显示器环境下指定显示位置 |
| R8 | DPI 自适应 | 随系统缩放比例动态调整 |
| R9 | 系统通知 | 调用操作系统原生通知 |

---

## 技术选型

### 核心架构：winit + 平台原生扩展

对于"桌面悬浮层"这种需要深度控制窗口行为的场景，推荐以 **winit** 为核心，配合平台原生 API 的轻量架构。Tauri/egui/Slint 等完整框架对"鼠标穿透"这类小众需求支持不完善，最终仍需下沉到原生层，直接用 raw winit + 平台代码反而是最短路径。

### 各层选型

| 层次 | 选型 | 版本 | 说明 |
|------|------|------|------|
| 窗口管理 | `winit` | 0.30 | 跨平台窗口创建、无边框、置顶、DPI 事件 |
| 原生窗口扩展 | `windows` (Win) / `objc2` + `objc2-app-kit` (Mac) | 0.58 / 0.6 | 鼠标穿透、透明背景等平台专属能力 |
| 渲染 | `softbuffer` + `tiny-skia` | 0.4 / 0.11 | CPU 渲染，零 GPU 依赖，适合轻量悬浮层 |
| 文字排版 | `cosmic-text` | 0.12 | 纯 Rust，支持多语言/CJK |
| 系统托盘 | `tray-icon` | 0.19 | 跨平台托盘（由 winit 同一团队维护） |
| 系统通知 | `notify-rust` | 4 | 跨平台，底层调用原生通知 API |
| 开机启动 | `auto-launch` | 0.6 | 跨平台注册自启动 |
| 数据持久化 | `serde` + `serde_json` + 本地 JSON | 1 | todo list 数据量极小，无需数据库 |
| 多显示器定位 | `winit` 原生 monitor 枚举 + 坐标变换 | — | 配合 DPI 缩放因子即可 |

### 备选方案对比

| 方案 | 适合度 | 评价 |
|------|--------|------|
| **Tauri v2** | 中等 | 托盘/通知/自启有插件生态，但鼠标穿透需要魔改 webview 底层，引入浏览器内核对悬浮层过重 |
| **egui + winit** | 中上 | 自带 UI 控件可用，但 GPU 渲染对漂浮组件过重，透明+穿透一样要写原生代码 |
| **Slint** | 较低 | 声明式 UI 舒适，但透明背景和鼠标穿透支持不明朗 |
| **winit + 原生扩展**（选择） | 最合适 | 无框架羁绊，所有特殊需求都由可控的原生代码实现 |

---

## 各需求实现路线

### R1 — 无边框窗口
`winit` 设置 `WindowAttributes::with_decorations(false)`，跨平台一致。

### R2 — 透明背景
- **Windows**: 通过 `raw-window-handle` 获取 `HWND`，调用 `DwmExtendFrameIntoClientArea` + `WS_EX_LAYERED` + `SetLayeredWindowAttributes`。
- **macOS**: 获取 `NSWindow` 后设 `setOpaque:NO` + `backgroundColor = [NSColor clearColor]`。

### R3 — 始终置顶
`winit` 0.30+ 提供 `WindowAttributes::with_window_level(WindowLevel::AlwaysOnTop)`，跨平台。

### R4 — 鼠标穿透（关键差异化需求，winit 不直接支持）
- **Windows**: `SetWindowLongPtrW(hwnd, GWL_EXSTYLE, WS_EX_TRANSPARENT | WS_EX_LAYERED)`
- **macOS**: `window.setIgnoresMouseEvents_(true)`
- 需设计穿透/不穿透切换机制（通过托盘菜单或快捷键）。

### R5 — 系统托盘
`tray-icon` 创建托盘图标 + 右键菜单，支持 Windows/macOS。

### R6 — 开机启动
`auto-launch` 通过以下方式注册：
- Windows: 注册表 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
- macOS: `~/Library/LaunchAgents/` plist

### R7 — 多显示器定位
`winit` 的 `EventLoop::available_monitors()` 枚举所有显示器，`MonitorHandle::position()` + `size()` 获取各屏幕物理坐标和逻辑尺寸。

### R8 — DPI 自适应
`winit` 提供 `WindowEvent::ScaleFactorChanged` 事件，`MonitorHandle::scale_factor()` 获取当前缩放比，配合 `tiny-skia` 的 `Transform::scale()` 做渲染缩放。

### R9 — 系统通知
`notify-rust` 调用原生通知（Windows Toast / macOS Notification Center）。

---

## 项目结构

```
focused-one/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── build.rs                    # 编译脚本（如有需要）
├── src/
│   ├── main.rs                 # 入口，事件循环
│   ├── window.rs               # 窗口创建 + 置顶/无边框/透明
│   ├── platform/
│   │   ├── mod.rs              # 平台抽象 trait：PlatformExt
│   │   ├── windows.rs          # WS_EX_TRANSPARENT, DWM 等
│   │   └── macos.rs            # ignoresMouseEvents, NSColor 等
│   ├── render/
│   │   ├── mod.rs              # 渲染模块入口
│   │   └── engine.rs           # tiny-skia + softbuffer 渲染
│   ├── tray.rs                 # 系统托盘 + 菜单
│   ├── notify.rs               # 系统通知封装
│   ├── todo.rs                 # todo 数据模型 + 持久化
│   └── config.rs               # 开机启动 / 配置管理
├── tests/
│   └── integration.rs          # 集成测试
├── resources/                  # 静态资源
│   └── icon.png                # 托盘图标
└── docs/
    └── architecture.md         # 本文档
```

---

## Cargo.toml 依赖配置

```toml
[package]
name = "focused-one"
version = "0.1.0"
edition = "2024"

[dependencies]
# 窗口管理
winit = "0.30"

# 原始窗口句柄
raw-window-handle = "0.6"

# CPU 渲染
softbuffer = "0.4"
tiny-skia = "0.11"

# 文字排版
cosmic-text = "0.12"

# 系统托盘
tray-icon = "0.19"

# 系统通知
notify-rust = "4"

# 开机启动
auto-launch = "0.6"

# 序列化
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# DPI 计算
dpi = "0.1"

# 通用工具
log = "0.4"
env_logger = "0.11"
thiserror = "2"

# 平台条件依赖 — Windows
[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = [
    "Win32_UI_WindowsAndMessaging",
    "Win32_Graphics_Dwm",
    "Win32_System_Com",
    "Win32_Foundation",
] }

# 平台条件依赖 — macOS
[target.'cfg(target_os = "macos")'.dependencies]
objc2 = "0.6"
objc2-foundation = "0.3"
objc2-app-kit = "0.3"

[dev-dependencies]
tempfile = "3"
```

---

## 架构原则

1. **平台抽象**：通过 `trait PlatformExt` 定义平台能力接口，`windows.rs` 与 `macos.rs` 各自实现，编译期条件编译决定编入哪个实现。
2. **最小依赖**：不引入大型框架，每个依赖有明确的不可替代理由。
3. **事件驱动**：以 `winit` 事件循环为核心，所有行为（渲染、用户交互、DPI 变化）都是事件的响应。
4. **数据与视图分离**：`todo.rs` 管理纯数据结构，`render/` 负责可视化，互不耦合。
5. **错误处理**：使用 `thiserror` 定义清晰的错误类型，`log` 记录运行时信息。
