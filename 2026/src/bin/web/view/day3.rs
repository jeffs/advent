use leptos::{
    ev,
    html::{self, h2, output, span, textarea},
    prelude::*,
};

use advent2026::day3;

use super::{row, section};

#[derive(Clone, Copy, Default)]
struct Context {
    part1_answer: RwSignal<Option<Vec<day3::Square>>>,
}

impl Context {
    fn set_input(self, input: &str) {
        if let Ok(forest) = input.parse() {
            *self.part1_answer.write() = Some(day3::solve_part1(&forest));
        }
    }
}

fn input(ctx: Context) -> impl IntoView {
    textarea().on(ev::input, move |event| {
        ctx.set_input(&event_target_value(&event));
    })
}

fn part1_output(answer: ReadSignal<Option<Vec<day3::Square>>>) -> impl IntoView {
    output().child(move || {
        let answer = answer.get()?;
        Some(span().class("answer").child(answer.len()))
    })
}

pub fn article() -> impl IntoView {
    let ctx = Context::default();
    html::article().child((
        h2().child("Day 3"),
        section("Input", input(ctx)),
        section(
            "Output",
            row("Part 1", part1_output(ctx.part1_answer.read_only())),
        ),
    ))
}
