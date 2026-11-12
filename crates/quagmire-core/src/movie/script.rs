//! A story sequence as data: the original's movie routine (CODE 4) run at
//! extraction with its constants - its loops unrolled, its nested helpers,
//! the scene's still parts and the costume table taken in - leaves a flat
//! list of the movie engine's primitives ([`Op`]) and of writes to the
//! A5 globals the engine keeps. What only the run knows (an actor's
//! place) stays a reference to its global ([`Val::Global`]).

/// A number, or a global read when the command runs (plus a constant).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Val {
    Int(i32),
    /// The A5 global at `addr` (`size` 1, 2 or 4 bytes, signed) + `add`
    Global { addr: i16, size: u8, add: i32 },
}

/// An argument of a command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg {
    Val(Val),
    /// A Pascal string (MacRoman decoded)
    Str(String),
    /// A rect's coordinates in QuickDraw order: top, left, bottom, right
    Rect([Val; 4]),
    /// The address of an A5 global (a VAR argument)
    Var(i16),
}

/// The movie engine's primitives, with the original routine each one
/// stands for and its arguments in the original's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// A write to an A5 global: Var, value (1, 2 or 4 bytes)
    Set1,
    Set2,
    Set4,
    /// seg4:0x0, actors inactive
    Reset,
    /// seg4:0x44(ticks)
    Wait,
    /// seg4:0x8c(actor, left, top - 102, right, bottom - 102, 24 frame
    /// words, facing)
    Actor,
    /// seg4:0x282(ticks per frame, frames)
    Play,
    /// seg4:0x4a6: the last caption drawn again in black
    EraseCaption,
    /// seg4:0x4d0(text, font, h, v, size, wait before, wait after, colour)
    Caption,
    /// seg4:0x40da(6 words, sheet, mask, port, flag, VAR rect)
    Stamp,
    /// seg1:0x4c1c(VAR source port, VAR destination port, source rect,
    /// destination rect): CopyBits srcCopy
    Copy,
    /// seg2:0x280(steps, flag): the screen faded to black
    FadeOut,
    /// seg2:0x2cc(steps, flag): back from black
    FadeIn,
    /// seg1:0x4a90(id, priority)
    Sound,
    /// seg3:0x96c(step): the domes' lights
    DomeLights,
    /// Toolbox: SetPort(port), ForeColor(colour), FillRect(rect, VAR
    /// pattern), FrameRect(rect), HideCursor
    SetPort,
    ForeColor,
    FillRect,
    FrameRect,
    HideCursor,
}

impl Op {
    pub const ALL: [Op; 20] = [
        Op::Set1,
        Op::Set2,
        Op::Set4,
        Op::Reset,
        Op::Wait,
        Op::Actor,
        Op::Play,
        Op::EraseCaption,
        Op::Caption,
        Op::Stamp,
        Op::Copy,
        Op::FadeOut,
        Op::FadeIn,
        Op::Sound,
        Op::DomeLights,
        Op::SetPort,
        Op::ForeColor,
        Op::FillRect,
        Op::FrameRect,
        Op::HideCursor,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Op::Set1 => "set1",
            Op::Set2 => "set2",
            Op::Set4 => "set4",
            Op::Reset => "reset",
            Op::Wait => "wait",
            Op::Actor => "actor",
            Op::Play => "play",
            Op::EraseCaption => "erase_caption",
            Op::Caption => "caption",
            Op::Stamp => "stamp",
            Op::Copy => "copy",
            Op::FadeOut => "fade_out",
            Op::FadeIn => "fade_in",
            Op::Sound => "sound",
            Op::DomeLights => "dome_lights",
            Op::SetPort => "set_port",
            Op::ForeColor => "fore_color",
            Op::FillRect => "fill_rect",
            Op::FrameRect => "frame_rect",
            Op::HideCursor => "hide_cursor",
        }
    }

    pub fn from_name(s: &str) -> Option<Op> {
        Op::ALL.into_iter().find(|o| o.name() == s)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cmd {
    pub op: Op,
    pub args: Vec<Arg>,
}

/// One story sequence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Script {
    /// intro, l10, l20, l30, l40, end
    pub name: String,
    pub cmds: Vec<Cmd>,
}
