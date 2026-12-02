//! Draws the floors Santa visits on a canvas.

// Not all usize step counts can be exactly represented as f64, nor do all f64
// values necessarily correspond to distinct physical pixels. We even let CSS
// stretch the canvas, which can cause blurriness anyway.
#![expect(clippy::cast_precision_loss, reason = "floating point pixel space")]

use leptos::{wasm_bindgen::JsCast, web_sys};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// Maps floor coordinates onto canvas pixels.
struct Scale {
    /// Pixels per step.
    x: f64,
    /// Pixels per floor.
    y: f64,
    /// The lowest floor visited, drawn at the bottom of the canvas.
    min: i32,
    /// Canvas height in pixels.
    height: f64,
}

impl Scale {
    /// Fits `floors` to a canvas of the given dimensions.
    fn new(floors: &[i32], width: f64, height: f64) -> Self {
        let min = floors.iter().copied().min().unwrap_or_default();
        let max = floors.iter().copied().max().unwrap_or_default();
        let steps = floors.len().saturating_sub(1).max(1);
        let range = (i64::from(max) - i64::from(min)).max(1);
        Self {
            x: width / steps as f64,
            y: height / range as f64,
            min,
            height,
        }
    }

    /// Returns the canvas y coordinate of `floor`.
    fn y(&self, floor: i32) -> f64 {
        let above_min = i64::from(floor) - i64::from(self.min);
        (above_min as f64).mul_add(-self.y, self.height)
    }

    /// Returns the canvas coordinates of `floor` at `step`.
    fn point(&self, step: usize, floor: i32) -> (f64, f64) {
        (step as f64 * self.x, self.y(floor))
    }
}

fn context_2d(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    canvas.get_context("2d").ok()??.dyn_into().ok()
}

/// Draws a horizontal line at the ground floor, below which lies the basement.
fn draw_ground(ctx: &CanvasRenderingContext2d, scale: &Scale, width: f64) {
    let y = scale.y(0);
    ctx.begin_path();
    ctx.move_to(0.0, y);
    ctx.line_to(width, y);
    ctx.set_stroke_style_str("gray");
    ctx.stroke();
}

/// Draws the line connecting successive floors.
fn draw_floors(ctx: &CanvasRenderingContext2d, scale: &Scale, floors: &[i32]) {
    ctx.begin_path();
    for (step, &floor) in floors.iter().enumerate() {
        let (x, y) = scale.point(step, floor);
        if step == 0 {
            ctx.move_to(x, y);
        } else {
            ctx.line_to(x, y);
        }
    }
    ctx.set_stroke_style_str("steelblue");
    ctx.stroke();
}

/// Clears `canvas`, then draws `floors` stretched to fill it.
pub fn draw(canvas: &HtmlCanvasElement, floors: &[i32]) {
    let Some(ctx) = context_2d(canvas) else {
        log::warn!("plot: canvas has no 2D context");
        return;
    };
    // Fun fact: Modern DOM APIs return f64 directly, but `web-sys` is generated
    // from an ancient Mozilla API pre-dating subpixel rendering.
    let width = f64::from(canvas.width());
    let height = f64::from(canvas.height());
    ctx.clear_rect(0.0, 0.0, width, height);
    let scale = Scale::new(floors, width, height);
    draw_ground(&ctx, &scale, width);
    draw_floors(&ctx, &scale, floors);
}
