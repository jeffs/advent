use leptos::{
    ev,
    html::{self, h2, output, span, textarea},
    prelude::*,
};

use advent2026::day2;

use super::{row, section};

#[derive(Clone, Copy, Default)]
struct Context {
    part1_answer: RwSignal<Option<usize>>,
    part2_answer: RwSignal<Option<day2::Part2Output>>,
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

fn part1_output(answer: ReadSignal<Option<usize>>) -> impl IntoView {
    output().child(move || {
        let answer = answer.get()?;
        Some(span().class("answer").child(answer))
    })
}

fn part2_output(answer: ReadSignal<Option<day2::Part2Output>>) -> impl IntoView {
    output().child(move || {
        let day2::Part2Output { colors, distance } = answer.get()?;
        Some((
            span().class("answer").child(distance),
            " = ",
            day2::render(&colors),
        ))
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
                row("Part 1", part1_output(ctx.part1_answer.read_only())),
                row("Part 2", part2_output(ctx.part2_answer.read_only())),
            ),
        ),
    ))
}
