// BSD 3-Clause License
// Copyright (c) 2026, Virtual Cable S.L.
// All rights reserved.
// Authors: Adolfo Gómez, dkmaster at dkmon dot com
// Authors: Andres Schumann, aschumann at virtualcable dot es

mod cursor;
mod gdi;
mod overlay;

use std::sync::Arc;
use std::sync::OnceLock;

use anyhow::Result;
use wgpu_text::glyph_brush::ab_glyph::FontRef;
pub use wgpu_text::glyph_brush::{OwnedSection, Section, Text};
use wgpu_text::{BrushBuilder, TextBrush};

pub use cursor::{CursorDraw, CursorRenderer, CursorSprite};
pub use overlay::{OverlayParams, OverlayRenderer};

/// Lightweight descriptor for an overlay queued for rendering.
#[derive(Debug, Clone)]
pub struct OverlayDesc {
    pub data_idx: usize,
    pub w: u32,
    pub h: u32,
    pub x: f32,
    pub y: f32,
    pub scale: f32,
}

pub struct TextRenderer {
    pub brush: TextBrush<FontRef<'static>>,
}

impl TextRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        font_data: &'static [u8],
    ) -> Self {
        let brush = BrushBuilder::using_font_bytes_vec(vec![font_data])
            .expect("Failed to build text brush")
            .build(device, 800, 600, format);
        let _ = queue;
        TextRenderer { brush }
    }

    pub fn queue_and_draw<'a>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        rpass: &mut wgpu::RenderPass<'a>,
        sections: &[OwnedSection],
    ) {
        let _ = self.brush.queue(device, queue, sections);
        self.brush.draw(rpass);
    }

    pub fn resize(&mut self, w: u32, h: u32, queue: &wgpu::Queue) {
        self.brush.resize_view(w as f32, h as f32, queue);
    }
}

// ── Shared GPU context ──────

struct GpuCtx {
    _instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    format: wgpu::TextureFormat,
    max_texture_size: u32,
}

static GPU: OnceLock<GpuCtx> = OnceLock::new();

fn gpu() -> &'static GpuCtx {
    GPU.get().expect("GPU not initialized")
}

fn gpu_from_window(window: &winit::window::Window) -> &'static GpuCtx {
    GPU.get_or_init(|| {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::from(window))
            .expect("Failed to create surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .expect("No suitable GPU adapter");

        let max_texture_size = adapter.limits().max_texture_dimension_2d;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("UDS"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits {
                max_texture_dimension_2d: max_texture_size,
                ..wgpu::Limits::default()
            },
            memory_hints: wgpu::MemoryHints::Performance,
            trace: wgpu::Trace::Off,
            experimental_features: wgpu::ExperimentalFeatures::disabled(),
        }))
        .expect("Failed to create GPU device");

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(caps.formats[0]);

        GpuCtx {
            _instance: instance,
            adapter,
            device,
            queue,
            format,
            max_texture_size,
        }
    })
}

// ── WgpuRenderer ──────

pub struct WgpuRenderer {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    pub gdi: gdi::GdiRenderer,
    pub overlay: OverlayRenderer,
    pub text: TextRenderer,
    pub cursor: CursorRenderer,
    _window: Arc<winit::window::Window>,
}

impl WgpuRenderer {
    pub fn new(window: Arc<winit::window::Window>, _w: u32, _h: u32) -> Result<Self> {
        let size = window.inner_size();

        let g = gpu_from_window(&window);

        let surface = g
            ._instance
            .create_surface(wgpu::SurfaceTarget::from(window.clone()))?;

        let caps = surface.get_capabilities(&g.adapter);
        let alpha_mode = caps
            .alpha_modes
            .iter()
            .copied()
            .find(|m| {
                matches!(
                    m,
                    wgpu::CompositeAlphaMode::PostMultiplied
                        | wgpu::CompositeAlphaMode::PreMultiplied
                        | wgpu::CompositeAlphaMode::Inherit
                )
            })
            .unwrap_or(wgpu::CompositeAlphaMode::Auto);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: g.format,
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&g.device, &config);

        let gdi = gdi::GdiRenderer::new(&g.device, g.format);
        let overlay = OverlayRenderer::new(&g.device, g.format);
        let cursor = CursorRenderer::new(&g.device, g.format);
        let mut text =
            TextRenderer::new(&g.device, &g.queue, g.format, crate::draw::INTER_FONT_DATA);
        text.resize(size.width, size.height, &g.queue);

        Ok(WgpuRenderer {
            surface,
            config,
            gdi,
            overlay,
            text,
            cursor,
            _window: window,
        })
    }

    pub fn upload_gdi(
        &mut self,
        rgba: &[u8],
        sw: u32,
        sh: u32,
        rects: Option<&[(u32, u32, u32, u32)]>,
    ) {
        let g = gpu();
        self.gdi.upload(&g.device, &g.queue, rgba, sw, sh, rects);
    }

    /// Builds a cursor sprite from a wire cursor shape (protocol §10).
    #[allow(clippy::too_many_arguments)]
    pub fn make_cursor_sprite(
        &self,
        width: u16,
        height: u16,
        hot_x: u16,
        hot_y: u16,
        rgba: &[u8],
        xor_mask: &[u8],
    ) -> CursorSprite {
        let g = gpu();
        CursorSprite::new(
            &g.device, &g.queue, width, height, hot_x, hot_y, rgba, xor_mask,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn update_and_render(
        &mut self,
        rgba: &[u8],
        sw: u32,
        sh: u32,
        overlays: &[OverlayParams],
        sections: &[OwnedSection],
        cursor: Option<&OverlayParams>,
        rects: Option<&[(u32, u32, u32, u32)]>,
    ) {
        self.render_frame(rgba, sw, sh, overlays, sections, cursor, None, rects, None);
    }

    /// Renders a URP session frame: like [`Self::update_and_render`], but the
    /// cursor is the two-pass XOR sprite (protocol §10) and `viewport`, when
    /// set, constrains the desktop quad to that surface-pixel rect
    /// (letterboxing when the remote image is not scaled to the window).
    /// Returns false when the frame did not reach the screen.
    #[allow(clippy::too_many_arguments)]
    pub fn render_urp(
        &mut self,
        rgba: &[u8],
        sw: u32,
        sh: u32,
        overlays: &[OverlayParams],
        sections: &[OwnedSection],
        cursor: Option<&CursorDraw<'_>>,
        rects: Option<&[(u32, u32, u32, u32)]>,
        viewport: Option<(f32, f32, f32, f32)>,
    ) -> bool {
        self.render_frame(
            rgba, sw, sh, overlays, sections, None, cursor, rects, viewport,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_frame(
        &mut self,
        rgba: &[u8],
        sw: u32,
        sh: u32,
        overlays: &[OverlayParams],
        sections: &[OwnedSection],
        legacy_cursor: Option<&OverlayParams>,
        xor_cursor: Option<&CursorDraw<'_>>,
        rects: Option<&[(u32, u32, u32, u32)]>,
        viewport: Option<(f32, f32, f32, f32)>,
    ) -> bool {
        let g = gpu();
        let sw = sw.min(g.max_texture_size);
        let sh = sh.min(g.max_texture_size);
        if sw == 0 || sh == 0 {
            return false;
        }

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            e if needs_configure(&e) => {
                // reconfigure() skips an unchanged size, so an outdated surface would never recover
                self.surface.configure(&g.device, &self.config);
                return false;
            }
            e => {
                shared::log::error!("Surface error: {e:?}");
                return false;
            }
        };
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let pw = self.config.width;
        let ph = self.config.height;

        let gdi_bg = self.gdi.upload(&g.device, &g.queue, rgba, sw, sh, rects);

        let mut enc = g
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("enc") });
        {
            let mut rp = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("rp"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            if let Some(ref bg) = gdi_bg {
                if let Some((vx, vy, vw, vh)) = viewport {
                    rp.set_viewport(vx, vy, vw, vh, 0.0, 1.0);
                }
                self.gdi.draw(&mut rp, bg);
                if viewport.is_some() {
                    rp.set_viewport(0.0, 0.0, pw as f32, ph as f32, 0.0, 1.0);
                }
            }
            self.overlay
                .upload_and_draw(&g.device, &g.queue, &mut rp, overlays, pw, ph);
            self.text
                .queue_and_draw(&g.device, &g.queue, &mut rp, sections);
            if let Some(cur) = legacy_cursor {
                self.overlay
                    .draw_single(&g.device, &g.queue, &mut rp, cur, pw, ph);
            }
            if let Some(cur) = xor_cursor {
                self.cursor.draw(&g.device, &g.queue, &mut rp, cur, pw, ph);
            }
        }
        g.queue.submit(std::iter::once(enc.finish()));
        self._window.pre_present_notify();
        g.queue.present(output);
        true
    }

    pub fn reconfigure(&mut self, w: u32, h: u32) {
        let g = gpu();
        let w = w.min(g.max_texture_size);
        let h = h.min(g.max_texture_size);
        if w == 0 || h == 0 {
            return;
        }
        if self.config.width == w && self.config.height == h {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&g.device, &self.config);
        self.text.resize(w, h, &g.queue);
    }
}

fn needs_configure(status: &wgpu::CurrentSurfaceTexture) -> bool {
    matches!(status, wgpu::CurrentSurfaceTexture::Outdated)
}

#[cfg(test)]
mod tests {
    use super::needs_configure;
    use wgpu::CurrentSurfaceTexture;

    #[test]
    fn outdated_surface_is_configured_again() {
        assert!(needs_configure(&CurrentSurfaceTexture::Outdated));
    }

    #[test]
    fn other_surface_errors_are_not_configured() {
        for status in [
            CurrentSurfaceTexture::Timeout,
            CurrentSurfaceTexture::Occluded,
            CurrentSurfaceTexture::Lost,
            CurrentSurfaceTexture::Validation,
        ] {
            assert!(!needs_configure(&status), "{status:?}");
        }
    }
}
