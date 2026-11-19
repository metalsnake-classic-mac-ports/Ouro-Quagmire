//! Gamepads (the Ouro ports' rule 10; the original has none). A button
//! (or a trigger) per game action and one throwing, set on the keys page;
//! the left stick walks and climbs too; the right stick aims in place of
//! the mouse: up and down move the aim like the mouse would (it stays
//! where it is when the stick is let go), and the mouse takes over again
//! as soon as it moves. Start opens the menu, Back the timeline; in the
//! menus and the timeline the D-pad or the left stick choose, A takes, B
//! goes back.

use std::time::Instant;

use sdl3::event::Event;
use sdl3::gamepad::{Axis, Button, Gamepad};
use sdl3::keyboard::Scancode;

/// A gamepad input that can be bound: a button, or a trigger pulled past
/// half way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadInput {
    Button(Button),
    Trigger(Axis),
}

/// Past this a stick or trigger counts as pressed (of 32767).
const PRESS: i16 = 16_000;
/// The right stick's dead zone for aiming.
const DEAD: f32 = 0.25;
/// Aim speed at full tilt: the 480 lines the aim bands span in 0.8 s.
const AIM_RATE: f32 = 600.0;
/// The aim's range: the original's screen lines in window coordinates
/// (`main.rs`, `aim_mouse`); Sammy's window is its whole screen.
const AIM_TOP: f32 = -68.0;
const AIM_BOTTOM: f32 = 411.0;
pub const QUAGMIRE_AIM: (f32, f32) = (AIM_TOP, AIM_BOTTOM);
pub const SAMMY_AIM: (f32, f32) = (0.0, 479.0);

impl PadInput {
    /// The name in the settings file (SDL's mapping names).
    pub fn id(self) -> String {
        match self {
            PadInput::Button(b) => b.string(),
            PadInput::Trigger(a) => a.string(),
        }
    }

    pub fn from_id(s: &str) -> Option<PadInput> {
        match Axis::from_string(s) {
            Some(a @ (Axis::TriggerLeft | Axis::TriggerRight)) => Some(PadInput::Trigger(a)),
            Some(_) => None,
            None => Button::from_string(s).map(PadInput::Button),
        }
    }

    /// The name for the player (the usual Xbox-style labels).
    pub fn label(self) -> String {
        let s = match self {
            PadInput::Trigger(Axis::TriggerLeft) => "LT",
            PadInput::Trigger(_) => "RT",
            PadInput::Button(b) => match b {
                Button::South => "A",
                Button::East => "B",
                Button::West => "X",
                Button::North => "Y",
                Button::LeftShoulder => "LB",
                Button::RightShoulder => "RB",
                Button::LeftStick => "L3",
                Button::RightStick => "R3",
                Button::DPadUp => "D-pad up",
                Button::DPadDown => "D-pad down",
                Button::DPadLeft => "D-pad left",
                Button::DPadRight => "D-pad right",
                Button::Start => "Start",
                Button::Back => "Back",
                Button::Guide => "Guide",
                other => return other.string(),
            },
        };
        s.into()
    }
}

/// Inputs a game action cannot have: the menu (Start), the timeline
/// (Back) and the system's button (Guide).
pub fn reserved(p: PadInput) -> bool {
    matches!(p, PadInput::Button(Button::Start | Button::Back | Button::Guide))
}

/// The left stick's directions (left, right, down, up: the order of the
/// first four game actions) from its axes.
pub fn stick_directions(x: i16, y: i16) -> [bool; 4] {
    [x < -PRESS, x > PRESS, y > PRESS, y < -PRESS]
}

/// The aim moved by the right stick's tilt `y` (-1..1, down positive) for
/// `dt` seconds, within `range` (top, bottom).
pub fn aim_step_in(aim: f32, y: f32, dt: f32, range: (f32, f32)) -> f32 {
    if y.abs() < DEAD {
        return aim;
    }
    // past the dead zone from 0 to full speed
    let t = (y.abs() - DEAD) / (1.0 - DEAD) * y.signum();
    (aim + t * AIM_RATE * dt).clamp(range.0, range.1)
}

pub struct Pad {
    sub: Option<sdl3::GamepadSubsystem>,
    pads: Vec<Gamepad>,
    /// The aim from the right stick, while it rules (else the mouse's)
    aim: Option<f32>,
    last_mouse: Option<(f32, f32)>,
    last_aim: Option<Instant>,
    /// The left stick's directions and the triggers' state at the last
    /// event, to see them cross
    stick: [bool; 4],
    triggers: [bool; 2],
}

impl Pad {
    pub fn new(sdl: &sdl3::Sdl) -> Pad {
        let sub = sdl.gamepad().map_err(|e| eprintln!("no gamepads: {e}")).ok();
        Pad { sub, pads: Vec::new(), aim: None, last_mouse: None, last_aim: None, stick: [false; 4], triggers: [false; 2] }
    }

    /// Gamepads plugged in or out (SDL reports those there at the start
    /// as added too).
    pub fn device(&mut self, e: &Event) {
        match e {
            Event::GamepadAdded { which, .. } => {
                if let Some(sub) = &self.sub {
                    match sub.open(*which) {
                        Ok(p) => self.pads.push(p),
                        Err(err) => eprintln!("gamepad: {err}"),
                    }
                }
            }
            Event::GamepadRemoved { which, .. } => self.pads.retain(|p| p.id().ok() != Some(*which)),
            _ => {}
        }
    }

    fn axis(&self, a: Axis) -> i16 {
        self.pads.iter().map(|p| p.axis(a)).max_by_key(|v| v.unsigned_abs()).unwrap_or(0)
    }

    fn held(&self, input: PadInput) -> bool {
        self.pads.iter().any(|p| match input {
            PadInput::Button(b) => p.button(b),
            PadInput::Trigger(a) => p.axis(a) > PRESS,
        })
    }

    /// The game actions held (bindings 0..6) and throwing (binding 6); the
    /// left stick adds the four directions.
    pub fn actions(&self, bindings: &[PadInput; 7]) -> ([bool; 6], bool) {
        let mut held = [false; 6];
        for (h, &b) in held.iter_mut().zip(bindings) {
            *h = self.held(b);
        }
        for (h, s) in held.iter_mut().zip(stick_directions(self.axis(Axis::LeftX), self.axis(Axis::LeftY))) {
            *h |= s;
        }
        (held, self.held(bindings[6]))
    }

    /// The aim's line for the core: the mouse's (`mouse_v`, from the
    /// window position `mouse`) until the right stick is tilted, then the
    /// stick's until the mouse moves again.
    pub fn aim(&mut self, mouse: (f32, f32), mouse_v: i16, now: Instant) -> i16 {
        self.aim_in(mouse, mouse_v, now, QUAGMIRE_AIM)
    }

    /// [`Pad::aim`] within `range` (top, bottom).
    pub fn aim_in(&mut self, mouse: (f32, f32), mouse_v: i16, now: Instant, range: (f32, f32)) -> i16 {
        let dt = self.last_aim.map_or(0.0, |t| now.duration_since(t).as_secs_f32()).min(0.1);
        self.last_aim = Some(now);
        if self.last_mouse.is_some_and(|m| m != mouse) {
            self.aim = None;
        }
        self.last_mouse = Some(mouse);
        let y = f32::from(self.axis(Axis::RightY)) / 32767.0;
        if y.abs() >= DEAD {
            let from = self.aim.unwrap_or(f32::from(mouse_v));
            self.aim = Some(aim_step_in(from, y, dt, range));
        }
        self.aim.map_or(mouse_v, |a| a.round() as i16)
    }

    /// A button pressed or a trigger pulled in this event (for binding).
    pub fn pressed(&mut self, e: &Event) -> Option<PadInput> {
        match *e {
            Event::GamepadButtonDown { button, .. } => Some(PadInput::Button(button)),
            Event::GamepadAxisMotion { axis: axis @ (Axis::TriggerLeft | Axis::TriggerRight), value, .. } => {
                let k = usize::from(axis == Axis::TriggerRight);
                let on = value > PRESS;
                let was = std::mem::replace(&mut self.triggers[k], on);
                (on && !was).then_some(PadInput::Trigger(axis))
            }
            _ => None,
        }
    }

    /// The key a pad event stands for in the menus and the timeline: the
    /// D-pad and the left stick (when it crosses) the arrows, A Return, B
    /// and Start Escape.
    pub fn menu_key(&mut self, e: &Event) -> Option<Scancode> {
        match *e {
            Event::GamepadButtonDown { button, .. } => match button {
                Button::DPadUp => Some(Scancode::Up),
                Button::DPadDown => Some(Scancode::Down),
                Button::DPadLeft => Some(Scancode::Left),
                Button::DPadRight => Some(Scancode::Right),
                Button::South => Some(Scancode::Return),
                Button::East | Button::Start => Some(Scancode::Escape),
                _ => None,
            },
            Event::GamepadAxisMotion { axis: Axis::LeftX | Axis::LeftY, .. } => {
                let now = stick_directions(self.axis(Axis::LeftX), self.axis(Axis::LeftY));
                let before = std::mem::replace(&mut self.stick, now);
                const KEYS: [Scancode; 4] = [Scancode::Left, Scancode::Right, Scancode::Down, Scancode::Up];
                (0..4).find(|&k| now[k] && !before[k]).map(|k| KEYS[k])
            }
            _ => None,
        }
    }

    /// The key a pad button stands for in play: Start the menu (Escape),
    /// Back the timeline (Backspace).
    pub fn play_key(e: &Event) -> Option<Scancode> {
        match *e {
            Event::GamepadButtonDown { button: Button::Start, .. } => Some(Scancode::Escape),
            Event::GamepadButtonDown { button: Button::Back, .. } => Some(Scancode::Backspace),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_go_both_ways() {
        for p in [PadInput::Button(Button::South), PadInput::Button(Button::DPadLeft), PadInput::Trigger(Axis::TriggerRight), PadInput::Trigger(Axis::TriggerLeft)] {
            assert_eq!(PadInput::from_id(&p.id()), Some(p), "{}", p.id());
        }
        assert_eq!(PadInput::from_id("leftx"), None, "a stick is no button");
        assert_eq!(PadInput::Button(Button::South).label(), "A");
    }

    /// Full tilt moves the aim over the whole range in 0.8 s; inside the
    /// dead zone it stays; it stops at the ends.
    #[test]
    fn the_stick_aims() {
        assert_eq!(aim_step_in(100.0, 0.2, 1.0, QUAGMIRE_AIM), 100.0);
        assert!((aim_step_in(100.0, 1.0, 0.1, QUAGMIRE_AIM) - 160.0).abs() < 1e-3);
        assert!((aim_step_in(100.0, -1.0, 0.1, QUAGMIRE_AIM) - 40.0).abs() < 1e-3);
        assert_eq!(aim_step_in(400.0, 1.0, 1.0, QUAGMIRE_AIM), AIM_BOTTOM);
        assert_eq!(aim_step_in(0.0, -1.0, 1.0, QUAGMIRE_AIM), AIM_TOP);
        // the half-way tilt goes slower than the full one
        assert!(aim_step_in(0.0, 0.6, 0.1, QUAGMIRE_AIM) < aim_step_in(0.0, 1.0, 0.1, QUAGMIRE_AIM));
    }

    #[test]
    fn the_left_stick_walks() {
        assert_eq!(stick_directions(-20_000, 0), [true, false, false, false]);
        assert_eq!(stick_directions(0, 20_000), [false, false, true, false]);
        assert_eq!(stick_directions(10_000, -10_000), [false; 4]);
    }
}
