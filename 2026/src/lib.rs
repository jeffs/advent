pub mod day1;
pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod day6;

pub mod color;

pub use color::Color;

pub mod prelude {
    pub use crate::color::{Display as _, ParseColors as _};
}
