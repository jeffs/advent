use crux_core::{
    App as CruxApp, Command,
    macros::effect,
    operation::{self, Operation, OperationKind},
    render::{RenderOperation, render},
};

/// We store speed in steps per thousand frames.
const SPEED_DIV: usize = 1000;

/// The maximum computable speed.
const SPEED_DIV_SQ: usize = SPEED_DIV * SPEED_DIV;

/// Cap speed computation input, e.g. slider value.
pub const SPEED_MAX: usize = 2 * SPEED_DIV;

#[derive(Clone, Debug)]
pub enum Event {
    /// Directs Santa to follow the supplied directions (string of '(' and ')').
    Input(String),
    /// Advances the solver.
    ///
    /// Triggered by resolution of [`RenderFrameOperation`].
    Step,
    /// Sets a speed derived from the value, which should be <= `SPEED_MAX`.
    Speed(usize),
}

/// Requests resolution in an animation frame.
///
/// The term "animation frame" here means a regularly scheduled UI update.
/// Resolving the effect may trigger a subsequent `Step` event, which in turn
/// may emit another `RenderFrameOperation`, and so on until work is complete.
#[derive(Debug)]
pub struct RenderFrameOperation;

impl Operation for RenderFrameOperation {
    type Output = ();
    const KIND: Option<OperationKind> = Some(OperationKind::Request);
}

impl operation::Request for RenderFrameOperation {}

#[effect]
#[derive(Debug)]
pub enum Effect {
    Render(RenderOperation),
    RenderFrame(RenderFrameOperation),
}

pub enum Direction {
    Up,
    Down,
}

impl Direction {
    const fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '(' => Self::Up,
            ')' => Self::Down,
            _ => return None,
        })
    }

    const fn to_char(&self) -> char {
        match self {
            Self::Up => '(',
            Self::Down => ')',
        }
    }

    /// Returns the floor this direction takes Santa to from `floor`.
    const fn follow(&self, floor: i32) -> i32 {
        match self {
            Self::Up => floor + 1,
            Self::Down => floor - 1,
        }
    }
}

struct SpeedModel {
    /// UI control value from which `computed` is calculated.
    slider: usize,
    /// How many steps to process per `SPEED_DIV` animation frames.
    computed: usize,
    /// How many steps had been taken when speed was last set.
    last_len: usize,
    /// How many frames have been rendered since speed was last set.
    frames: usize,
}

impl Default for SpeedModel {
    fn default() -> Self {
        Self {
            slider: SPEED_DIV,
            computed: SPEED_DIV,
            last_len: 0,
            frames: 0,
        }
    }
}

pub struct Model {
    /// Directions Santa is following.
    directions: Vec<Direction>,
    /// Floors Santa has visited, starting with 0.
    ///
    /// Element `i + 1` is the floor after following direction `i`, so the last
    /// element is the answer to part 1 once every direction has been followed.
    floors: Vec<i32>,
    /// How many directions first bring Santa to the basement.
    ///
    /// This is the answer to part 2 once every direction has been followed.
    basement_index: Option<usize>,
    speed: SpeedModel,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            directions: Vec::new(),
            floors: vec![0],
            basement_index: None,
            speed: SpeedModel::default(),
        }
    }
}

impl Model {
    /// Returns how many directions Santa has followed.
    const fn index(&self) -> usize {
        self.floors.len() - 1
    }

    /// Returns true until Santa has followed every direction.
    const fn needs_step(&self) -> bool {
        self.index() < self.directions.len()
    }

    /// Follows a single direction.
    fn step(&mut self) {
        let Some(direction) = self.directions.get(self.index()) else {
            return;
        };
        let floor = self.floors.last().copied().unwrap_or_default();
        self.floors.push(direction.follow(floor));
    }

    /// Take however many steps `speed` dictates.
    fn advance(&mut self) {
        self.speed.frames += 1;
        // The range goes from how many steps we've taken on these directions,
        // to how many steps we want to have taken, after this many frames since
        // the last time speed was set.
        let got = self.floors.len() - self.speed.last_len;
        let want = self.speed.frames * self.speed.computed / SPEED_DIV;
        for _ in got..want {
            self.step();
        }
    }
}

#[derive(Clone, Default)]
pub struct ViewModel {
    /// Directions Santa is following.
    pub input: String,
    /// Floors Santa has visited, starting with 0.
    pub floors: Vec<i32>,
    pub basement_index: Option<usize>,
    /// The value of the speed input control, e.g. slider.
    pub speed: usize,
}

impl ViewModel {
    /// Returns how many directions Santa has followed.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.floors.len().saturating_sub(1)
    }

    /// Returns the floor where Santa is. Starts at 0.
    #[must_use]
    pub fn floor(&self) -> i32 {
        self.floors.last().copied().unwrap_or_default()
    }
}

#[derive(Default)]
pub struct App;

/// Renders, and requests another frame if directions remain.
fn animate(model: &Model) -> Command<Effect, Event> {
    if model.needs_step() {
        render().and(Command::request_from_shell(RenderFrameOperation).then_send(|()| Event::Step))
    } else {
        render()
    }
}

fn update_input(input: &str, model: &mut Model) -> Command<Effect, Event> {
    let Some(directions) = input.trim_end().chars().map(Direction::from_char).collect() else {
        log::trace!("input should contain only parentheses");
        return Command::done();
    };
    let already_animating = model.needs_step();
    model.directions = directions;
    model.floors = vec![0];
    model.basement_index = None;
    model.speed.last_len = model.floors.len();
    model.speed.frames = 0;
    if already_animating {
        render()
    } else {
        animate(model)
    }
}

/// Computes a speed based on the slider value.
///
/// If we're slowing down (below the default of one step per frame), `slider` is
/// the number of steps to take per `SPEED_DIV` frames. If we're speeding up, we
/// instead apply a simple formula so that moving a slider the same distance to
/// either side of the default value will have a proportionate effect, e.g.
/// halving or doubling.
fn compute_speed(slider: usize) -> usize {
    if slider <= SPEED_DIV {
        return slider;
    }
    SPEED_MAX
        .checked_sub(slider)
        .and_then(|d| SPEED_DIV_SQ.checked_div(d))
        .unwrap_or(SPEED_DIV_SQ)
}

fn update_speed(slider: usize, model: &mut Model) -> Command<Effect, Event> {
    model.speed = SpeedModel {
        slider,
        computed: compute_speed(slider),
        last_len: model.floors.len(),
        frames: 0,
    };
    render()
}

impl CruxApp for App {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Input(s) => update_input(&s, model),
            Event::Step => {
                model.advance();
                animate(model)
            }
            Event::Speed(n) => update_speed(n, model),
        }
    }

    fn view(&self, model: &Model) -> ViewModel {
        ViewModel {
            input: model.directions.iter().map(Direction::to_char).collect(),
            floors: model.floors.clone(),
            basement_index: model.basement_index,
            speed: model.speed.slider,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resolves animation frames. Render is a no-op.
    fn process_effects(effects: impl Iterator<Item = Effect>) {
        for effect in effects {
            match effect {
                Effect::Render(_) => (),
                Effect::RenderFrame(mut request) => {
                    request.resolve(()).expect("resolving animation frame");
                }
            }
        }
    }

    /// Processes the event and resolves requests until no commands remain.
    fn run(event: Event, model: &mut Model) {
        let mut commands = vec![App.update(event, model)];
        while let Some(mut command) = commands.pop() {
            process_effects(command.effects());
            commands.extend(command.events().map(|event| App.update(event, model)));
        }
    }

    #[test]
    fn compute_speed_works() {
        assert_eq!(compute_speed(SPEED_DIV), SPEED_DIV);
        assert_eq!(compute_speed(0), 0);
        assert_eq!(compute_speed(SPEED_MAX), SPEED_DIV * SPEED_DIV);
    }

    #[test]
    fn frames_record_every_floor() {
        let mut model = Model::default();
        run(Event::Input("(()".to_string()), &mut model);
        assert_eq!(model.floors, [0, 1, 2, 1]);
    }

    #[test]
    fn first_frame_takes_a_step() {
        let mut model = Model::default();
        drop(App.update(Event::Input("((".to_string()), &mut model));
        drop(App.update(Event::Step, &mut model));
        assert_eq!(model.floors, [0, 1]);
    }

    #[test]
    fn input_while_animating_does_not_request_second_frame() {
        let mut model = Model::default();
        let mut first = App.update(Event::Input("((".to_string()), &mut model);
        first.expect_render().expect_render_frame();
        App.update(Event::Input("()".to_string()), &mut model)
            .expect_only_render();
        assert_eq!(model.floors, [0]);
    }

    #[test]
    fn bad_input_is_ignored() {
        let mut model = Model::default();
        run(Event::Input("(x".to_string()), &mut model);
        assert_eq!(App.view(&model).input, "");
    }

    #[test]
    fn trailing_newline_is_ignored() {
        let mut model = Model::default();
        run(Event::Input("(((\n".to_string()), &mut model);
        assert_eq!(App.view(&model).floor(), 3);
    }

    #[test]
    fn part1_examples_get_correct_answers() {
        for (inputs, want) in [
            (&[""][..], 0), // Empty input produces the answer 0.
            (&["(())", "()()"][..], 0),
            (&["(((", "(()(()(", "))((((("], 3),
            (&["())", "))("], -1),
            (&[")))", ")())())"], -3),
        ] {
            for input in inputs {
                let mut model = Model::default();
                run(Event::Input(input.to_string()), &mut model);
                assert_eq!(App.view(&model).floor(), want, "{input}");
            }
        }
    }
}
