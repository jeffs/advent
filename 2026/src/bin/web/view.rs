use leptos::{
    ev,
    html::{self, h1, h2, h3, header, main, span, textarea},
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

fn part1_output(ctx: &Context) -> impl IntoView + use<> {
    let answer = ctx.part1_answer.read_only();
    span().child(move || {
        let answer = answer.read();
        let answer = (*answer)?;
        let expansion = answer.map(|id| id.to_string()).join(" * ");
        Some(format!("{} = {expansion}", day1::render(answer)))
    })
}

fn part2_output(ctx: &Context) -> impl IntoView + use<> {
    let answer = ctx.part2_answer.read_only();
    span().child(move || {
        let answer = answer.read();
        let answer = (*answer)?;
        let expansion = answer.map(|id| id.to_string()).join(" * ");
        Some(format!("{} = {expansion}", day1::render(answer)))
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
        main().child((
            h2().child("Day 1"),
            section("Input", day1_input(ctx.clone())),
            section(
                "Output",
                (
                    row("Part 1", part1_output(&ctx)),
                    row("Part 2", part2_output(&ctx)),
                ),
            ),
        )),
    )
}
