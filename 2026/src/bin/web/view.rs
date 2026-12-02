use leptos::{
    ev,
    html::{self, article, h1, h2, h3, header, main, span, textarea},
    prelude::*,
};

use advent2026::day1;

#[derive(Clone, Default)]
struct Context {
    part1_answer: RwSignal<Option<day1::Output>>,
    part2_answer: RwSignal<Option<day1::Output>>,
}

impl Context {
    fn set_ids(&self, ids: Vec<i32>) {
        *self.part1_answer.write() = day1::solve_part1(&ids).ok();
        *self.part2_answer.write() = day1::solve_part2(&ids).ok();
    }
}

fn day1_input(ctx: Context) -> impl IntoView + use<> {
    textarea().on(ev::input, move |event| {
        if let Ok(ids) = day1::parse(&event_target_value(&event)) {
            ctx.set_ids(ids);
        };
    })
}

fn output(answer: ReadSignal<Option<day1::Output>>) -> impl IntoView + use<> {
    html::output().child(move || {
        let answer = answer.read();
        let answer = (*answer)?;
        Some((
            span().class("answer").child(day1::render(answer)),
            " = ",
            answer.map(|id| id.to_string()).join(" * "),
        ))
    })
}

fn row(label: &'static str, child: impl IntoView) -> impl IntoView {
    html::label()
        .class("row")
        .child((span().child((label, ":")), child))
}

fn section(title: &str, child: impl IntoView) -> impl IntoView {
    html::section().child((h3().child(title), child))
}

pub fn root() -> impl IntoView {
    let ctx = Context::default();
    (
        header().child(h1().child("Advent of Code 2026")),
        main().child(article().child((
            h2().child("Day 1"),
            section("Input", day1_input(ctx.clone())),
            section(
                "Output",
                (
                    row("Part 1", output(ctx.part1_answer.read_only())),
                    row("Part 2", output(ctx.part2_answer.read_only())),
                ),
            ),
        ))),
    )
}
