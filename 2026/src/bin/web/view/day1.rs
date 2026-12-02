use leptos::{
    ev,
    html::{self, h2, span, textarea},
    prelude::*,
};

use advent2026::day1;

use super::{row, section};

#[derive(Clone, Default)]
struct Context {
    part1_answer: RwSignal<Option<day1::Output>>,
    part2_answer: RwSignal<Option<day1::Output>>,
}

impl Context {
    fn set_ids(&self, ids: &[i32]) {
        *self.part1_answer.write() = day1::solve_part1(ids).ok();
        *self.part2_answer.write() = day1::solve_part2(ids).ok();
    }
}

fn input(ctx: Context) -> impl IntoView + use<> {
    textarea().on(ev::input, move |event| {
        if let Ok(ids) = day1::parse(&event_target_value(&event)) {
            ctx.set_ids(&ids);
        }
    })
}

fn output(answer: ReadSignal<Option<day1::Output>>) -> impl IntoView + use<> {
    html::output().child(move || {
        let answer = answer.get()?;
        Some((
            span().class("answer").child(answer.product),
            " = ",
            answer
                .ids
                .iter()
                .map(i32::to_string)
                .collect::<Vec<_>>()
                .join(" * "),
        ))
    })
}

pub fn article() -> impl IntoView {
    let ctx = Context::default();
    html::article().child((
        h2().child("Day 1"),
        section("Input", input(ctx.clone())),
        section(
            "Output",
            (
                row("Part 1", output(ctx.part1_answer.read_only())),
                row("Part 2", output(ctx.part2_answer.read_only())),
            ),
        ),
    ))
}
