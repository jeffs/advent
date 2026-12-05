mod day1;
mod day2;
mod day3;

use leptos::{
    html::{self, h1, h3, header, main, span},
    prelude::*,
};

fn row(label: &'static str, child: impl IntoView) -> impl IntoView {
    html::label()
        .class("row")
        .child((span().child((label, ":")), child))
}

fn section(title: &str, child: impl IntoView) -> impl IntoView {
    html::section().child((h3().child(title), child))
}

pub fn root() -> impl IntoView {
    (
        header().child(h1().child("Advent of Code 2026")),
        main().child((day1::article(), day2::article(), day3::article())),
    )
}
