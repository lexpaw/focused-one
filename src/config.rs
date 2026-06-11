//! 配置管理
//!
//! 管理应用配置的加载、保存，以及开机启动注册。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 应用配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// 是否启用鼠标穿透
    pub mouse_pass_through: bool,
    /// 窗口在显示器上的位置 ("top-right" | "top-left" | "bottom-right" | "bottom-left")
    pub position: String,
    /// 目标显示器索引 (0 = 主显示器)
    pub monitor_index: usize,
    /// 窗口宽度 (逻辑像素)
    pub width: f64,
    /// 窗口高度 (逻辑像素)
    pub height: f64,
    /// 是否开机启动
    pub auto_launch: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            mouse_pass_through: true,
            position: String::from("top-right"),
            monitor_index: 0,
            width: 400.0,
            height: 600.0,
            auto_launch: false,
        }
    }
}

impl AppConfig {
    /// 从配置文件加载
    pub fn load_from(path: &PathBuf) -> Result<Self, ConfigError> {
        if path.exists() {
            let data = std::fs::read_to_string(path).map_err(ConfigError::Io)?;
            serde_json::from_str(&data).map_err(ConfigError::Parse)
        } else {
            Ok(Self::default())
        }
    }

    /// 保存配置到文件
    #[allow(dead_code)]
    pub fn save_to(&self, path: &PathBuf) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(ConfigError::Io)?;
        }
        let data = serde_json::to_string_pretty(self).map_err(ConfigError::Parse)?;
        std::fs::write(path, data).map_err(ConfigError::Io)
    }

    /// 获取配置文件路径
    pub fn config_path() -> Result<PathBuf, ConfigError> {
        let dir = dirs::config_dir().ok_or(ConfigError::NoConfigDir)?;
        Ok(dir.join("focused-one").join("config.json"))
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON 解析错误: {0}")]
    Parse(#[from] serde_json::Error),

    #[error("无法获取配置目录")]
    NoConfigDir,
}

/// 加载配置的便捷方法
pub fn load() -> Result<AppConfig, ConfigError> {
    let path = AppConfig::config_path()?;
    AppConfig::load_from(&path)
}

/// 保存配置的便捷方法
#[allow(dead_code)]
pub fn save(cfg: &AppConfig) -> Result<(), ConfigError> {
    let path = AppConfig::config_path()?;
    cfg.save_to(&path)
}

/// 开机启动管理
#[allow(dead_code)]
pub struct AutoStartup {
    inner: auto_launch::AutoLaunch,
}

#[allow(dead_code)]
impl AutoStartup {
    /// 创建开机启动管理器
    pub fn new() -> Result<Self, auto_launch::Error> {
        let inner = auto_launch::AutoLaunchBuilder::new()
            .set_app_name("Focused One")
            .set_app_path(&std::env::current_exe().unwrap_or_default().to_string_lossy())
            .build()?;

        Ok(Self { inner })
    }

    /// 是否已启用开机启动
    pub fn is_enabled(&self) -> bool {
        self.inner.is_enabled().unwrap_or(false)
    }

    /// 启用开机启动
    pub fn enable(&self) -> Result<(), auto_launch::Error> {
        self.inner.enable()
    }

    /// 禁用开机启动
    pub fn disable(&self) -> Result<(), auto_launch::Error> {
        self.inner.disable()
    }
}
