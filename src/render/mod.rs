//! 渲染模块
//!
//! 负责将 todo 数据渲染为像素缓冲区，通过 softbuffer 显示到窗口。
//! 使用 tiny-skia 做 2D 绘制，cosmic-text 做文字排版。

pub mod engine;
