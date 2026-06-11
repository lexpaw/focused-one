//! 渲染引擎
//!
//! 基于 tiny-skia + softbuffer 的 CPU 像素渲染管线。
//! 使用 cosmic-text 做文字布局，swash 做字形栅格化。

use cosmic_text::{Attrs, Buffer, Color, FontSystem, Metrics, Shaping};
use cosmic_text::{SwashCache, SwashContent};
use tiny_skia::Pixmap;
use winit::dpi::PhysicalSize;
use winit::window::Window;

/// 渲染引擎
///
/// 管理字体系统和字形缓存。
pub struct RenderEngine {
    font_system: FontSystem,
    swash_cache: SwashCache,
}

impl RenderEngine {
    /// 创建渲染引擎
    pub fn new() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
        }
    }

    /// 渲染一帧到指定窗口
    ///
    /// `items` 为待渲染文本行的切片，每行一条。
    /// `mouse_pass_through` 控制背景是否透明（穿透时透明，否则不透明）。
    pub fn render_frame(
        &mut self,
        window: &Window,
        size: PhysicalSize<u32>,
        items: &[&str],
        mouse_pass_through: bool,
    ) {
        use std::num::NonZeroU32;

        let width = size.width as usize;
        let height = size.height as usize;

        let Some(w) = NonZeroU32::new(size.width) else { return };
        let Some(h) = NonZeroU32::new(size.height) else { return };

        // 创建 softbuffer 上下文与表面
        let context = softbuffer::Context::new(window).expect("softbuffer context");
        let mut surface = softbuffer::Surface::new(&context, window).expect("softbuffer surface");
        surface.resize(w, h).expect("resize surface");

        // 背景：穿透模式透明，正常模式不透明深色背景
        let mut pixmap = Pixmap::new(size.width, size.height).unwrap();
        if mouse_pass_through {
            // 穿透模式：alpha=1 确保 WS_EX_LAYERED 下逐像素点击测试生效
            let bg = tiny_skia::ColorU8::from_rgba(0, 0, 0, 1).premultiply();
            for p in pixmap.pixels_mut() {
                *p = bg;
            }
        } else {
            // 正常模式：不透明深色背景
            let bg = tiny_skia::ColorU8::from_rgba(30, 30, 30, 255).premultiply();
            for p in pixmap.pixels_mut() {
                *p = bg;
            }
        }

        // 逐行渲染文本
        let font_size = 16.0;
        let line_height = 26.0;

        for (i, &text) in items.iter().enumerate() {
            let line_y = 10.0 + i as f32 * line_height;

            // 为每行创建一个独立的 Buffer
            let mut buffer = Buffer::new(
                &mut self.font_system,
                Metrics {
                    font_size,
                    line_height,
                },
            );
            buffer.set_size(&mut self.font_system, Some(width as f32), Some(height as f32));
            buffer.set_text(
                &mut self.font_system,
                text,
                Attrs::new().color(Color::rgba(255, 255, 255, 230)),
                Shaping::Advanced,
            );

            // 布局
            buffer.shape_until_scroll(&mut self.font_system, false);

            // 遍历每行的 glyph
            for line in buffer.lines.iter() {
                let Some(layout_lines) = line.layout_opt() else {
                    continue;
                };

                for layout in layout_lines.iter() {
                    for glyph in layout.glyphs.iter() {
                        // 转换为物理坐标
                        let physical = glyph.physical((0.0, line_y), 1.0);

                        // 栅格化
                        if let Some(image) = self
                            .swash_cache
                            .get_image_uncached(&mut self.font_system, physical.cache_key)
                        {
                            let px = physical.x + image.placement.left;
                            let py = physical.y - image.placement.top;
                            let iw = image.placement.width as u32;
                            let ih = image.placement.height as u32;

                            match image.content {
                                SwashContent::Mask => {
                                    for row in 0..ih {
                                        for col in 0..iw {
                                            let alpha =
                                                image.data[(row * iw + col) as usize];
                                            if alpha == 0 {
                                                continue;
                                            }
                                            let tx = px + col as i32;
                                            let ty = py + row as i32;
                                            if tx < 0
                                                || ty < 0
                                                || tx >= size.width as i32
                                                || ty >= size.height as i32
                                            {
                                                continue;
                                            }
                                            let pixels = pixmap.pixels_mut();
                                            let p = &mut pixels[(ty as u32 * size.width + tx as u32) as usize];
                                            let src_a = alpha as u32;
                                            let inv = 255 - src_a;
                                            let r = ((src_a * 255 + inv * p.red() as u32) / 255) as u8;
                                            let g = ((src_a * 255 + inv * p.green() as u32) / 255) as u8;
                                            let b = ((src_a * 255 + inv * p.blue() as u32) / 255) as u8;
                                            let a = src_a.saturating_add(
                                                inv * p.alpha() as u32 / 255,
                                            ) as u8;
                                            *p = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
                                        }
                                    }
                                }
                                SwashContent::Color => {
                                    for row in 0..ih {
                                        for col in 0..iw {
                                            let idx = ((row * iw + col) * 4) as usize;
                                            let cr = image.data[idx];
                                            let cg = image.data[idx + 1];
                                            let cb = image.data[idx + 2];
                                            let ca = image.data[idx + 3];
                                            if ca == 0 {
                                                continue;
                                            }
                                            let tx = px + col as i32;
                                            let ty = py + row as i32;
                                            if tx < 0
                                                || ty < 0
                                                || tx >= size.width as i32
                                                || ty >= size.height as i32
                                            {
                                                continue;
                                            }
                                            let pixels = pixmap.pixels_mut();
                                            let p = &mut pixels[(ty as u32 * size.width + tx as u32) as usize];
                                            let src_a = ca as u32;
                                            let inv = 255 - src_a;
                                            let r = ((src_a * cr as u32 + inv * p.red() as u32) / 255) as u8;
                                            let g = ((src_a * cg as u32 + inv * p.green() as u32) / 255) as u8;
                                            let b = ((src_a * cb as u32 + inv * p.blue() as u32) / 255) as u8;
                                            let a = src_a.saturating_add(
                                                inv * p.alpha() as u32 / 255,
                                            ) as u8;
                                            *p = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }

        // 将 pixmap 写入 softbuffer
        let mut sb_buffer = surface.buffer_mut().expect("buffer lock");
        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                if let Some(p) = pixmap.pixel(x as u32, y as u32) {
                    sb_buffer[idx] = u32::from_le_bytes([p.red(), p.green(), p.blue(), p.alpha()]);
                }
            }
        }
        sb_buffer.present().expect("present buffer");
    }
}
