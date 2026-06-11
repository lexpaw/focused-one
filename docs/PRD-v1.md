# Focused One — 产品需求规格文档 (PRD)

> 版本：v1.0.0-alpha  
> 日期：2026-06-10  
> 状态：开发中

---

## 1. 产品概述

### 1.1 产品定位

**Focused One** 是一款桌面悬浮信息面板应用。用户可以通过无边框、透明背景、始终置顶的浮动窗口，在桌面上直接查看待办事项（todo list），同时鼠标可穿透窗口正常操作下层应用。

### 1.2 目标用户

需要在不切换窗口、不中断工作流的前提下随时查看和管理待办事项的用户。

### 1.3 核心价值

- **零干扰**：窗口透明置顶但不抢占鼠标焦点，不打断用户正在进行的操作
- **低资源占用**：CPU 渲染、零 GPU 依赖
- **跨平台**：同时支持 Windows 和 macOS

---

## 2. 功能需求

### 2.1 已实现功能

#### FR-01 无边框窗口

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |
| 实现方式 | winit `WindowAttributes::with_decorations(false)` |

窗口无标题栏、无边框、无系统窗口装饰，仅显示内容区域。

#### FR-02 透明背景

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |
| 实现方式 | winit 透明 + 平台原生 API 双重保障 |

- **winit 层面**：`WindowAttributes::with_transparent(true)` 声明透明窗口属性
- **Windows 层面**：调用 `DwmExtendFrameIntoClientArea` 将 DWM 玻璃效果扩展至整个客户区，实现完全透明
- **macOS 层面**：设置 `NSWindow.setOpaque:NO` + `backgroundColor = NSColor.clearColor`

#### FR-03 始终置顶

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |
| 实现方式 | winit `WindowLevel::AlwaysOnTop` |

窗口始终置于所有普通窗口之上，不可被其他窗口遮挡。

#### FR-04 鼠标穿透

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |
| 实现方式 | 平台原生 API |

- **Windows**：通过 `SetWindowLongPtrW` 设置 `WS_EX_TRANSPARENT | WS_EX_LAYERED` 扩展样式，鼠标事件直接穿透到下层窗口
- **macOS**：通过 `NSWindow.setIgnoresMouseEvents:true` 忽略鼠标事件

穿透模式默认启用，由 `AppConfig.mouse_pass_through` 控制。后续版本将通过托盘菜单提供切换入口。

#### FR-05 待办事项数据模型

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |
| 实现方式 | `serde_json` + 本地 JSON 文件持久化 |

数据模型 `TodoItem`：

| 字段 | 类型 | 说明 |
|------|------|------|
| `id` | `u64` | 唯一标识，自增 |
| `content` | `String` | 事项内容文本 |
| `completed` | `bool` | 是否已完成 |
| `created_at` | `i64` | 创建时间（Unix 时间戳） |
| `order` | `i32` | 排序权重（越大越靠前） |

`TodoStore` 提供：
- `load()` / `save()` — 从用户数据目录 (`dirs::data_dir()/focused-one/todos.json`) 加载和保存
- `add(content)` — 新增待办项，返回引用
- `toggle(id)` — 切换完成状态，返回是否成功
- `remove(id)` — 删除待办项，返回是否成功

#### FR-06 文字渲染

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |
| 实现方式 | cosmic-text (布局) + swash (栅格化) + tiny-skia (画布) + softbuffer (显示) |

渲染管线：
```
TodoItem → 拼装文本 "[ ] 内容"  →  cosmic-text Buffer →  shape_until_scroll (布局)
  →  LayoutGlyph → physical() → CacheKey → SwashCache::get_image_uncached() (栅格化)
  →  SwashImage →  alpha blending →  tiny-skia Pixmap (画布)
  →  softbuffer Surface →  窗口显示
```

特点：
- 纯 CPU 渲染，无 GPU 依赖
- 支持 Mask 和 Color 两种字形数据格式的 alpha blending
- 默认字体大小 16px，行高 26px
- 白色文字（rgba 255,255,255,230）渲染在透明背景上

#### FR-07 配置管理

| 属性 | 值 |
|------|-----|
| 优先级 | P1 |
| 状态 | 已实现 |
| 存储路径 | `dirs::config_dir()/focused-one/config.json` |

`AppConfig` 配置项：

| 字段 | 类型 | 默认值 | 说明 |
|------|------|--------|------|
| `mouse_pass_through` | `bool` | `true` | 是否启用鼠标穿透 |
| `position` | `String` | `"top-right"` | 窗口在显示器上的定位（预留） |
| `monitor_index` | `usize` | `0` | 目标显示器索引 |
| `width` | `f64` | `400.0` | 窗口宽度（逻辑像素） |
| `height` | `f64` | `600.0` | 窗口高度（逻辑像素） |
| `auto_launch` | `bool` | `false` | 是否开机启动（预留） |

#### FR-08 示例数据自动填充

| 属性 | 值 |
|------|-----|
| 优先级 | P2 |
| 状态 | 已实现 |

首次启动（无已有数据时）自动添加 3 条示例待办项：
1. "欢迎使用 Focused One"
2. "点击托盘图标切换穿透模式"
3. "窗口置顶且鼠标穿透"

#### FR-09 关闭窗口隐藏到托盘

| 属性 | 值 |
|------|-----|
| 优先级 | P1 |
| 状态 | 已实现 |

收到 `WindowEvent::CloseRequested` 时，自动保存数据后隐藏窗口（`set_visible(false)`），程序继续在系统托盘运行。真正退出只能通过托盘菜单「退出」。

#### FR-10 DPI 自适应性

| 属性 | 值 |
|------|-----|
| 优先级 | P1 |
| 状态 | 已实现 |
| 实现方式 | winit `WindowEvent::ScaleFactorChanged` 事件处理 |

监听系统缩放因子变化，通知窗口更新尺寸并触发重绘。

#### FR-11 窗口尺寸响应

| 属性 | 值 |
|------|-----|
| 优先级 | P1 |
| 状态 | 已实现 |
| 实现方式 | winit `WindowEvent::Resized` 事件处理 |

窗口尺寸变化时自动触发内容重绘，保证渲染与窗口尺寸一致。

#### FR-12 持续渲染循环

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |

通过 `RedrawRequested` → 渲染 → `request_redraw()` 形成连续渲染循环。首帧由 `about_to_wait()` 触发。

---

### 2.2 模块骨架已具备、待连线激活的功能

#### FR-13 系统托盘

| 属性 | 值 |
|------|-----|
| 优先级 | P0 |
| 状态 | 已实现 |
| 文件 | `src/tray.rs` |

`SystemTray` 已实现：
- 从 RGBA 数据创建托盘图标（indigo 色圆形图标）
- 右键菜单包含：**鼠标穿透**（CheckMenuItem 带 √ 勾选标记）、**显示窗口**、**退出**
- `handle_event()` 方法返回 `TrayAction` 枚举用于主循环分发
- 在 `AppState::init_tray()` 中创建，`about_to_wait()` 中通过 `MenuEvent::receiver().try_recv()` 轮询事件
- 鼠标穿透切换时同步更新菜单勾选状态

#### FR-14 系统通知（骨架已就绪）

| 属性 | 值 |
|------|-----|
| 优先级 | P2 |
| 状态 | 模块已实现，尚未被调用 |
| 文件 | `src/notify.rs` |

- `send(title, body)` — 发送系统原生通知
- `send_with_timeout(title, body, timeout_ms)` — 带超时的通知

#### FR-15 开机启动管理（骨架已就绪）

| 属性 | 值 |
|------|-----|
| 优先级 | P2 |
| 状态 | 模块已实现，尚未被调用 |
| 文件 | `src/config.rs` (AutoStartup) |

`AutoStartup` 已实现：
- `new()` — 创建自启动管理器（基于 `auto-launch` crate）
- `is_enabled()` / `enable()` / `disable()`

#### FR-16 多显示器定位（骨架已就绪）

| 属性 | 值 |
|------|-----|
| 优先级 | P2 |
| 状态 | `PlatformExt::anchor_to_monitor()` 接口已定义，实现为 TODO |
| 文件 | `src/platform/mod.rs` + `windows.rs` / `macos.rs` |

---

## 3. 系统架构

### 3.1 整体架构图

```
┌─────────────────────────────────────────────────┐
│                    main.rs                        │
│  ┌───────────┐  ┌──────────┐  ┌──────────────┐  │
│  │ AppState  │  │ EventLoop│  │ ApplicationHandler│
│  └─────┬─────┘  └──────────┘  └──────────────┘  │
└────────┼─────────────────────────────────────────┘
         │
   ┌─────┼──────┬──────────┬──────────┬───────────┐
   │     │      │          │          │           │
   ▼     ▼      ▼          ▼          ▼           ▼
┌────┐┌────┐┌──────┐┌────────┐┌────────┐┌──────────┐
│win ││todo││config││platform││render  ││tray/     │
│dow ││.rs ││.rs   ││/mod.rs ││/engine ││notify    │
│.rs ││    ││      ││        ││.rs     ││.rs       │
└──┬─┘└──┬─┘└──┬───┘└───┬────┘└───┬────┘└────┬─────┘
   │     │      │        │         │          │
   ▼     ▼      ▼        ▼         ▼          ▼
winit serde  dirs   raw-window  cosmic-text tray-icon
       JSON   JSON   -handle    tiny-skia  notify-rust
                    windows/    softbuffer auto-launch
                    objc2       swash
```

### 3.2 模块职责

| 模块 | 路径 | 职责 |
|------|------|------|
| 入口 | `src/main.rs` | 初始化 → 加载配置/数据 → 启动事件循环 → 调度各模块 |
| 窗口 | `src/window.rs` | `WindowConfig` 配置、`WindowAttributes` 构建、平台扩展应用 |
| 平台抽象 | `src/platform/mod.rs` | `PlatformExt` trait 定义 |
| Windows 实现 | `src/platform/windows.rs` | `WS_EX_TRANSPARENT`、`DwmExtendFrameIntoClientArea` |
| macOS 实现 | `src/platform/macos.rs` | `setIgnoresMouseEvents`、`NSColor.clearColor` |
| 渲染 | `src/render/engine.rs` | 字形栅格化 → pixmap → softbuffer 显示 |
| 数据 | `src/todo.rs` | `TodoItem` / `TodoStore` / JSON 持久化 |
| 配置 | `src/config.rs` | `AppConfig` 加载/保存、`AutoStartup` 开机启动 |
| 托盘 | `src/tray.rs` | `SystemTray` 托盘图标 + 右键菜单 |
| 通知 | `src/notify.rs` | 系统原生通知封装 |

### 3.3 技术栈

| 层次 | 选型 | 版本 |
|------|------|------|
| 窗口管理 | winit | 0.30 |
| 原始窗口句柄 | raw-window-handle | 0.6 |
| CPU 渲染 | softbuffer + tiny-skia | 0.4 / 0.11 |
| 文字排版 | cosmic-text | 0.12 |
| 字形栅格 | swash (via cosmic-text) | 0.1 |
| 系统托盘 | tray-icon | 0.19 |
| 系统通知 | notify-rust | 4 |
| 开机启动 | auto-launch | 0.6 |
| 数据持久化 | serde + serde_json | 1 |
| 日志 | log + env_logger | 0.4 / 0.11 |
| 错误处理 | thiserror | 2 |
| 配置目录 | dirs | 6 |
| Windows API | windows | 0.58 |
| macOS API | objc2 + objc2-app-kit | 0.6 / 0.3 |

---

## 4. 数据流

### 4.1 启动流程

```
主函数启动
  │
  ├─ 初始化日志 (env_logger)
  ├─ 加载配置 (config::load)
  │   └─ 读取 config.json 或使用默认值
  ├─ 加载数据 (TodoStore::load)
  │   └─ 读取 todos.json 或使用空列表
  ├─ 空数据时填充示例条目
  ├─ 创建 EventLoop
  ├─ 构造 AppState
  └─ event_loop.run_app(&mut app)
        │
        └─ resumed() 回调
              ├─ 创建窗口 (winit)
              ├─ 应用平台扩展 (透明 + 穿透)
              ├─ 初始化 RenderEngine
              └─ 请求首帧重绘
                    │
                    └─ RedrawRequested 回调
                          ├─ 读取 TodoStore 数据
                          ├─ 遍历渲染待办文字
                          └─ 请求下一帧 (连续渲染循环)
```

### 4.2 退出流程

```
托盘菜单「退出」点击
  │
  ├─ TodoStore::save() → todos.json
  └─ event_loop.exit()

窗口关闭按钮 / Alt+F4
  │
  ├─ TodoStore::save() → todos.json
  └─ window.set_visible(false) → 隐藏到托盘（不退出）
```

---

## 5. 平台兼容性

| 特性 | Windows | macOS |
|------|---------|-------|
| 无边框窗口 | winit 通用 | winit 通用 |
| 透明背景 | `DwmExtendFrameIntoClientArea` | `NSColor.clearColor` |
| 始终置顶 | winit `AlwaysOnTop` | winit `AlwaysOnTop` |
| 鼠标穿透 | `WS_EX_TRANSPARENT` | `setIgnoresMouseEvents:` |
| CPU 渲染 | softbuffer (BGRA) | softbuffer (平台 RGBA) |
| 字形栅格 | swash (通用) | swash (通用) |
| 系统托盘 | tray-icon | tray-icon |
| 系统通知 | Windows Toast | Notification Center |
| 开机启动 | 注册表 Run | LaunchAgents plist |
| DPI 缩放 | winit `ScaleFactorChanged` | winit `ScaleFactorChanged` |

---

## 6. 非功能需求

### NFR-01 资源占用

- **CPU**：仅渲染循环消耗，空闲时 ~0%（事件驱动设计，持续请求重绘但操作系统合成器会合并）
- **内存**：基础占用 < 20 MB（无 JS 引擎、无 GPU 资源）
- **磁盘**：数据文件 < 10 KB 量级

### NFR-02 启动性能

- 冷启动至窗口显示：< 2 秒（依赖已在编译时链接）

### NFR-03 可靠性

- 配置加载失败时：降级使用默认配置，不阻塞启动
- 数据加载失败时：降级使用空列表，不阻塞启动
- 平台扩展失败时：warn 日志记录，不中断运行
- 退出时自动保存数据，防止数据丢失

### NFR-04 可维护性

- 平台差异通过条件编译 (`#[cfg(windows)]` / `#[cfg(target_os = "macos")]`) 隔离
- 核心逻辑与平台无关，共享一套代码
- 模块职责单一，每个 Rust 源文件不超过 200 行

---

## 7. 已知限制

| 编号 | 描述 | 影响 | 计划 |
|------|------|------|------|
| LIM-01 | 渲染循环为连续模式（每帧重绘），非事件驱动 | 空闲时仍有 CPU 占用 | 后续改为 `ControlFlow::Wait` + 脏标记 |
| LIM-02 | ~~系统托盘尚未激活~~ | ~~只能通过任务管理器关闭程序~~ | v1.0 已解决 |
| LIM-03 | 多显示器定位功能待实现 | 仅使用主显示器 | v1.2 实现 |
| LIM-04 | 无用户交互（穿透模式下无法点击待办项切换状态） | 待办项仅可查看，不可操作 | v1.1 增加交互模式切换 |
| LIM-05 | 配置文件加载但启动后未保存 | 运行时配置变更无法持久化 | 退出时保存 |
| LIM-06 | macOS 编译未验证 | 代码已编写但仅在 Windows 环境通过编译检查 | 需在 macOS 环境测试 |

---

## 8. 术语表

| 术语 | 说明 |
|------|------|
| 鼠标穿透 | 鼠标事件不被子窗口捕获，直接传递给下层窗口，如同窗口不存在 |
| 置顶 | 窗口始终显示在其他窗口之上 |
| softbuffer | 一个 CPU 端的像素缓冲区，直接写入窗口表面 |
| tiny-skia | 纯 Rust 实现的 2D 图形库（Skia 子集） |
| cosmic-text | 纯 Rust 的文字排版引擎，支持多语言和 CJK |
| swash | 字体栅格化库，将矢量字形转为位图 |
| DWM | Desktop Window Manager，Windows 桌面窗口管理器 |
