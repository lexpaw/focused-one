//! Todo 数据模型与持久化
//!
//! 管理待办事项的增删改查，数据以 JSON 格式存储在用户配置目录。

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// 单个待办项
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TodoItem {
    /// 唯一标识
    pub id: u64,
    /// 内容文本
    pub content: String,
    /// 是否已完成
    pub completed: bool,
    /// 创建时间 (Unix 时间戳)
    pub created_at: i64,
    /// 排序权重 (越大越靠前)
    pub order: i32,
}

/// 待办存储
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TodoStore {
    /// 所有待办项
    pub items: Vec<TodoItem>,
    /// 自增 ID 计数器
    next_id: u64,
}

impl TodoStore {
    /// 从默认路径加载
    pub fn load() -> Result<Self, StoreError> {
        let path = Self::data_path()?;
        if path.exists() {
            let data = std::fs::read_to_string(&path).map_err(StoreError::Io)?;
            serde_json::from_str(&data).map_err(StoreError::Parse)
        } else {
            Ok(Self::default())
        }
    }

    /// 保存到默认路径
    pub fn save(&self) -> Result<(), StoreError> {
        let path = Self::data_path()?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(StoreError::Io)?;
        }
        let data = serde_json::to_string_pretty(self).map_err(StoreError::Parse)?;
        std::fs::write(&path, data).map_err(StoreError::Io)
    }

    /// 添加新事项
    pub fn add(&mut self, content: String) -> &TodoItem {
        let id = self.next_id;
        self.next_id += 1;

        self.items.push(TodoItem {
            id,
            content,
            completed: false,
            created_at: Self::now_timestamp(),
            order: 0,
        });

        // 按创建顺序排列
        self.items.sort_by_key(|i| -i.order);
        self.items.last().unwrap()
    }

    /// 切换完成状态
    #[allow(dead_code)]
    pub fn toggle(&mut self, id: u64) -> bool {
        if let Some(item) = self.items.iter_mut().find(|i| i.id == id) {
            item.completed = !item.completed;
            true
        } else {
            false
        }
    }

    /// 删除事项
    #[allow(dead_code)]
    pub fn remove(&mut self, id: u64) -> bool {
        let len = self.items.len();
        self.items.retain(|i| i.id != id);
        self.items.len() < len
    }

    /// 获取数据文件路径
    fn data_path() -> Result<PathBuf, StoreError> {
        let dir = dirs::data_dir()
            .ok_or(StoreError::NoDataDir)?;
        Ok(dir.join("focused-one").join("todos.json"))
    }

    fn now_timestamp() -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("IO 错误: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON 解析错误: {0}")]
    Parse(#[from] serde_json::Error),

    #[error("无法获取用户数据目录")]
    NoDataDir,
}
