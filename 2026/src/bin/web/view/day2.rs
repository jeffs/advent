use leptos::{
    ev,
    html::{self, h2, span, textarea},
    prelude::*,
};

use advent2026::day2;

use super::{row, section};

#[derive(Clone, Copy, Default)]
struct Context {
    part1_answer: RwSignal<Option<usize>>,
    part2_answer: RwSignal<Option<usize>>,
}

impl Context {
    fn set_colors(self, colors: &[day2::Color]) {
        *self.part1_answer.write() = Some(day2::solve_part1(colors));
        *self.part2_answer.write() = Some(day2::solve_part2(colors));
    }
}

fn input(ctx: Context) -> impl IntoView {
    textarea().on(ev::input, move |event| {
        if let Ok(colors) = day2::parse(event_target_value(&event).trim_end()) {
            ctx.set_colors(&colors);
        }
    })
}

fn output(answer: ReadSignal<Option<usize>>) -> impl IntoView {
    html::output().child(move || {
        let answer = answer.get()?;
        Some(span().class("answer").child(answer))
    })
}

pub fn article() -> impl IntoView {
    let ctx = Context::default();
    html::article().child((
        h2().child("Day 2"),
        section("Input", input(ctx)),
        section(
            "Output",
            (
                row("Part 1", output(ctx.part1_answer.read_only())),
                row("Part 2", output(ctx.part2_answer.read_only())),
            ),
        ),
    ))
}
