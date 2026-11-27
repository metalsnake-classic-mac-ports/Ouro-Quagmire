//! The game: New Game, level changes and one frame of the original's main
//! loop (seg5:0x6b80), in the original's order.
//!
//! Ported so far: New Game (seg2:0x13ba), teleporting into a level
//! (seg2:0x1222, without its presentation), placing the robot at a
//! teleporter (seg1:0x5530), the robot's start values (seg1:0x5736,
//! 0x56f0, 0x57a0), the death check (seg2:0x4cc4), the robot's frame
//! (seg2:0x79a4) with the states listed in `robot.rs`, the arrival
//! dome's sound (seg3:0x96c) and aiming (seg5:0x5e7a). Not yet: input
//! actions, the status bar's rules, walls, movers, enemies, the
//! projectile, items, falling and the other robot states - a frame that
//! needs one of them sets [`Game::unported`].

use crate::level::{Level, Script};
use crate::random::Random;
use crate::rect::Rect;

/// A sound the original starts with seg1:0x4a90(id, priority).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sound {
    pub id: i16,
    pub priority: i16,
}

/// The sheet a sprite is cut from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Sheet {
    /// The robot facing right; facing left its mirrored sheet (the source
    /// rect is already mirrored, seg3:0xb88)
    RobotRight,
    RobotLeft,
    Mover,
    Projectile,
    /// An enemy's sheet by its kind
    Enemy(i16),
    /// Sammy: the robot blinking while invincible (`-0x185c` facing left,
    /// `-0x1858` right; true: facing right)
    RobotInvincible(bool),
    /// Sammy's bonus (picture 220, mask 221; CODE 3 0x0)
    Bonus,
    /// Sammy's ending (picture 311, mask 312; `crate::sammy_ending`)
    Ending,
    /// Sammy's hook (picture 188, mask 189; CODE 3 0x1362)
    Hook,
    /// Sammy's helicopter rotor (picture 186, mask 187; CODE 3 0x1082,
    /// 0x170c)
    Rotor,
}

/// One entry of the sprite queue (seg3:0x8b0): drawn in this order over
/// the level picture, but not over the status bar (y 292..344).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sprite {
    pub sheet: Sheet,
    pub source: Rect,
    pub dest: Rect,
    /// Where it was drawn last frame (the slot's +2): seg3:0x6b8 restores
    /// this and the destination from the offscreen
    pub old: Rect,
    /// What it shows, the same from frame to frame (not the original's):
    /// 0 the robot, 10 + k mover k, 20 + i enemy i, 30 the projectile, 40
    /// Sammy's bonus, 50 + i the pelican's young, 60 + i the laser's flash,
    /// 70 + i its bolt, 80 + i the bomber's bomb, 90 + i the knight's lance,
    /// 1 Sammy's hook, 2 its rotor (for drawing between frames)
    pub id: u16,
}

/// Where the original draws: the level's offscreen (`-0xd94`, the picture
/// the sprites are drawn over) or the window (`-0xd34`; what is drawn only
/// there stays until something is drawn over it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Surface {
    Offscreen,
    Window,
    /// Sammy: enemy i's saved background (see [`Source::Saved`])
    Saved(u8),
    /// Sammy: enemy i's own sheet (see [`Source::Slot`])
    Slot(u8),
    /// Sammy: a save buffer (`crate::draw_sammy::Buffer`)
    Buffer(crate::draw_sammy::Buffer),
}

/// What a copy reads from: a surface, or a sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Source {
    Offscreen,
    Window,
    /// PICT 132 (`-0xd90`): the projectile, domes, the dome lights, cards
    Small,
    /// PICT 131 (`-0xd8c`): its mask
    SmallMask,
    /// An enemy kind's sheet (`-0x628 + 4 k`) and mask (`-0x5f0 + 4 k`)
    Enemy(i16),
    EnemyMask(i16),
    /// Sammy: the background saved under enemy i (`-0x197a + 4 i`, 18 x 32;
    /// the red robot, CODE 7 0x2bb4)
    Saved(u8),
    /// Sammy: enemy i's own copy of its kind's sheet (`-0x1858 + 4 i`; CODE
    /// 2 0x1550 loads one per enemy)
    Slot(u8),
    /// Sammy: a picture by its id (the level's platform set, the items')
    Picture(i16),
    /// Sammy: a save buffer (`crate::draw_sammy::Buffer`)
    Buffer(crate::draw_sammy::Buffer),
}

/// A drawing call of the game routines (not the sprite pass, the status
/// bar or a level's own drawing), in the original's order: the frontend
/// carries them out on its offscreen and window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Stamp {
    /// `CopyBits`, srcCopy
    Copy { from: Source, to: Surface, src: Rect, dst: Rect },
    /// `CopyMask`
    Mask { from: Source, mask: Source, to: Surface, src: Rect, mask_rect: Rect, dst: Rect },
    /// `EraseRect`: the level's background pattern (tiled from (0, 0))
    Erase { to: Surface, rect: Rect },
    /// `FillRect` with QuickDraw's `black` pattern (`-0x46`)
    Fill { to: Surface, rect: Rect },
    /// `MoveTo` + `LineTo` with a pen of (width, height) in a QuickDraw
    /// colour (`ForeColor` number: 33 black, 69 yellow, ...)
    Line { to: Surface, from: (i16, i16), end: (i16, i16), pen: (i16, i16), color: i32 },
    /// A level was entered (seg2:0x1222): its picture replaces both
    /// surfaces before the stamps after this one
    Level,
    /// Sammy's ending: text line `line` (of `crate::sammy_ending::ENDING_LINES`)
    /// drawn centred at y 220 into the window (font "Star Trek", 18 point,
    /// white)
    EndingText { line: u8 },
}

/// A level left through a teleporter (the Ouro ports' level records): one
/// run from entering the level to leaving it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Run {
    pub level: i16,
    /// The level the teleporter leads to (51 after level 50: the end)
    pub to: i16,
    /// Frames played in the level (30 a second at the original's speed)
    pub frames: u32,
    /// Deaths in the level since entering it
    pub deaths: u32,
}

impl Run {
    /// The level is done: left forward, to a higher level.
    pub fn done(&self) -> bool {
        self.to > self.level
    }
}

/// What the Mac reports in a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Input {
    /// `GetKeys`: key code k is bit k mod 8 of byte k / 8.
    pub keymap: [u8; 16],
    pub button: bool,
    /// `GetMouse` in the play window: horizontal, vertical.
    pub mouse: (i16, i16),
    /// The priorities the two sound channels play now (-1: idle).
    pub sound_channels: [i16; 2],
    /// `TickCount`: 60ths of a second since some start (the Option keys'
    /// repeat guards compare two of them).
    pub ticks: i32,
}

impl Default for Input {
    fn default() -> Input {
        Input { keymap: [0; 16], button: false, mouse: (0, 0), sound_channels: [-1, -1], ticks: 0 }
    }
}

/// The robot's record at `-0xd30` (offsets in comments).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Robot {
    /// +0..+4: set from `mode` by seg1:0x57a0
    pub mode_flags: [bool; 5],
    /// +5 (`-0xd2b`)
    pub b5: bool,
    /// +6 (`-0xd2a`): disintegrate (state 0 goes to 30); on a ladder: step
    /// off and fall (left / right while hanging)
    pub dying: bool,
    /// +7 (`-0xd29`): facing right
    pub facing_right: bool,
    /// +8 (`-0xd28`)
    pub platform: i16,
    /// +0xa (`-0xd26`), +0xc (`-0xd24`)
    pub state: i16,
    pub sub: i16,
    /// +0xe (`-0xd22`)
    pub mode: i16,
    /// +0x10 (`-0xd20`): fall speed, ladder or teleporter number
    pub v: i16,
    /// +0x12: last frame's rect
    pub old_rect: Rect,
    /// +0x1a (`-0xd16`)
    pub rect: Rect,
    /// +0x22 (`-0xd0e`): source rect in the robot sheet
    pub source: Rect,
    /// +0x2a (`-0xd06`)
    pub w2a: i16,
    /// +0x2c (`-0xd04`)
    pub lives: i16,
    /// +0x2e (`-0xd02`): energy as last drawn
    pub energy_shown: i16,
    /// +0x30 (`-0xd00`)
    pub energy: i16,
    /// +0x32 (`-0xcfe`): score as last drawn
    pub score_shown: i32,
    /// +0x36 (`-0xcfa`)
    pub score: i32,
    /// +0x36 + 4 i, i 1..10 (bytes)
    pub a: [bool; 11],
    /// +0x5e + 4 i (byte), +0x60 + 4 i (word), i 1..10 (Sammy: +0x9a + 4 i,
    /// i 1..20 - its projectiles bonus sets 20 without filling 11-20)
    pub b: [(bool, i16); 21],
    /// +0x8a (`-0xca6`)
    pub projectiles: i16,
    /// +0x8c (`-0xca4`)
    pub w8c: i16,
    /// +0x8e (`-0xca2`): the aim before this frame's change
    pub aim_before: i16,
    /// +0x90 (`-0xca0`): 1..17
    pub aim: i16,
    /// +0x92 (`-0xc9e`): a projectile in flight
    pub throwing: bool,
    /// +0x94 (`-0xc9c`): the projectile's source rect (PICT 132)
    pub p_source: Rect,
    /// +0x9c (`-0xc94`): its rect last frame
    pub p_old: Rect,
    /// +0xa4 (`-0xc8c`): its rect
    pub p_rect: Rect,
    /// +0xac (`-0xc84`): its kind (1, 2) or, exploding, 1000..1004
    pub p_kind: i16,
    /// +0xae (`-0xc82`): frames since thrown
    pub p_time: i16,
    /// +0xb0, +0xb2 (`-0xc80`, `-0xc7e`): its speed
    pub p_vx: i16,
    pub p_vy: i16,
    /// What only Sammy's record has (`crate::sammy`)
    #[serde(default)]
    pub sammy: crate::sammy::SammyRobot,
}

/// The game state the original keeps in its globals.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Game {
    /// The level scripts (from the data pack; not part of a saved state)
    #[serde(skip)]
    pub scripts: Vec<Script>,
    /// Sammy's ending: its text lines' widths in their font (from the data
    /// pack, by the frontend; not part of a saved state). Without them a
    /// line is 0 wide at x 320, as the differential tests' recorder has it.
    #[serde(skip)]
    pub ending_widths: Vec<i16>,
    pub level: Level,
    pub robot: Robot,
    pub rng: Random,
    /// `-0x856`
    pub previous_level: i16,
    /// `-0x858`: the teleporter the robot arrived at (for a restart)
    pub arrival: i16,
    /// `-0x85c`
    pub playing: bool,
    /// `-0x596`
    pub paused: bool,
    /// `-0x5b4`
    pub ticks_per_frame: i16,
    /// `-0x59e` (single)
    pub gravity: f32,
    /// `-0xeb4 .. -0xeaa`: left, right, down, up, jump, special (characters)
    pub keys: [i16; 6],
    /// `-0x10e`: mouse aiming (set at start-up)
    pub aim_enabled: bool,
    /// `screenBits.bounds.bottom` (`-0xa6`): the aim bands depend on it
    pub screen_height: i16,
    /// What the Sound Tool's two channels play (priorities, -1 idle) - the
    /// original asks (seg1:0x49f4, 0x4a30); the frontend's mixer tells.
    pub sound_channels: [i16; 2],
    /// `-0xd98` (v, h), `-0xd9c`: the mouse this and last time
    pub mouse: (i16, i16),
    pub mouse_before: (i16, i16),
    /// `-0x54d`, `-0x54e`
    pub jump_kept: bool,
    pub b54e: bool,
    /// `-0x53c`, `-0x54c`: this frame's and last frame's key map
    pub keymap: [u8; 16],
    pub keymap_before: [u8; 16],
    /// `-0x108`: a key kept from state 13 for the next frame
    pub key_kept: i16,
    /// A Command key menu command this frame.
    pub menu: Option<crate::input::MenuCommand>,
    /// Sammy's `-0x16a`: a sequence counter (CODE 7 0x3780 ff.); below 10
    /// the robot plays as usual
    #[serde(default)]
    pub sequence: i16,
    /// `-0xe86`: the scratch rect many routines share (Sammy's `-0x2702`)
    pub scratch: Rect,
    /// Sammy's two more scratch rects, `-0x26fa` and `-0x26f2`
    #[serde(default)]
    pub scratch2: Rect,
    #[serde(default)]
    pub scratch3: Rect,
    /// Sammy's `-0x3e8`: set to 1 when the robot hooks onto a wire
    #[serde(default)]
    pub wire_hooked: i16,
    /// Sammy's ending (CODE 7 0x3a00)
    #[serde(default)]
    pub ending: crate::sammy_ending::Ending,
    /// Sammy's `-0x482`: the warp of three projectiles straight up was
    /// used (CODE 5 0x66e8; cleared by New Game)
    #[serde(default)]
    pub warp_used: bool,
    /// Sammy's `-0x3f0`: the hook's rect, 5 px above the head when it goes
    /// out (CODE 2 0x7122)
    #[serde(default)]
    pub hook_rect: Rect,
    /// Sammy's `-0x178`: where the rotor was drawn last (CODE 3 0x1082)
    #[serde(default)]
    pub rotor_rect: Rect,
    /// Sammy: a note's page (1-14) to show this frame (CODE 7 0x5840, a
    /// window of text waiting for a click - the frontend's)
    #[serde(default)]
    pub note_shown: Option<i16>,
    /// Sammy's `-0x162`: the note last read
    #[serde(default)]
    pub note_index: i16,
    /// Sammy's bonus flying across the window (CODE 3 0x0)
    #[serde(default)]
    pub bonus: crate::bonus::Bonus,
    /// Sounds started this frame.
    pub sounds: Vec<Sound>,
    /// No lives left (seg2:0x141e): the frontend waits for the sounds,
    /// plays 416 and goes back to the title.
    pub game_over: bool,
    /// `-0xd9e`: an Option cheat was used (no movies after levels 10-40,
    /// "PASSWORD: INVALID", no more Option+T)
    pub cheated: bool,
    /// The sprite queue (seg3:0x948 clears it, seg3:0x8b0 adds, seg3:0x6b8
    /// draws): at most 15 - the robot, 5 movers, 7 enemies and the
    /// projectile never fill it.
    pub sprites: Vec<Sprite>,
    /// `-0x12c`, `-0x130`: `TickCount` now and when an Option key with a
    /// repeat guard (M, G, S) was last held
    pub cheat_now: i32,
    pub cheat_last: i32,
    /// A story sequence to play now (seg2:0x49c8: after the level of that
    /// number; 50 is the end, after which the game goes back to the title)
    pub movie: Option<i16>,
    /// The game is won (through level 50's exit): back to the title
    pub finished: bool,
    /// The mouse of this frame's input (`GetMouse` is called deep inside
    /// seg2:0x1222)
    pub(crate) frame_mouse: (i16, i16),
    /// The first part of the original this frame needed that is not ported.
    pub unported: Option<String>,
    /// The level's still parts as seg2:0x5f2 drew them into the offscreen
    /// when the robot came in (`crate::draw::still_parts`), for the
    /// frontend's level picture; `picture_serial` counts the levels entered.
    pub picture: Vec<crate::draw::Blit>,
    /// Sammy: the level's drawing (CODE 2 0x40bc, `crate::draw_sammy`) as
    /// QuickDraw calls, for the frontend; `picture` stays empty
    #[serde(default)]
    pub sammy_picture: Vec<crate::draw_sammy::Paint>,
    pub picture_serial: u32,
    /// This frame's changes to the level picture.
    pub stamps: Vec<Stamp>,
    /// The Ouro ports' rules (`../CLAUDE.md`, "How every port plays"):
    /// deaths are counted instead of lives taken, no game over. Off for
    /// the differential tests (the original's lives).
    pub count_deaths: bool,
    /// A port fix (BUGS.md, "The crawler's middle frame"): the crawler
    /// crawls through all three of its frames. Off for the differential
    /// tests; a setting, not part of a saved state.
    #[serde(skip)]
    pub fix_crawler: bool,
    /// A port fix (BUGS.md, "Sammy's witch dodge starts from her number"):
    /// her dodge test starts from "no dodge" instead of her number, so a
    /// witch at number 1 (a fan level's) does not turn every frame. Off for
    /// the differential tests; a setting, not part of a saved state.
    #[serde(skip)]
    pub fix_witch_dodge: bool,
    /// A port change (NOTES.md "Port improvements", asked for 2026-11-27):
    /// Sammy takes an item [`crate::sammy_lock::PICKUP_REACH`] pixels
    /// further to either side; the original looks only at a strip 2
    /// pixels wide in the robot's middle. Off for the differential tests;
    /// a setting, not part of a saved state.
    #[serde(skip)]
    pub easy_pickup: bool,
    /// Deaths so far (with `count_deaths`).
    pub deaths: u32,
    /// Frames played in this level (since the robot came in through a
    /// teleporter; a death does not reset it).
    pub level_frames: u32,
    /// Deaths in this level since the robot came in.
    pub level_deaths: u32,
    /// The level left through a teleporter this frame.
    pub run: Option<Run>,
    /// Frames played since New Game (the rewind's timeline).
    pub frames: u64,
}

pub(crate) const ENERGY_FULL: i16 = 114;

impl Game {
    /// Full energy: Quagmire's 114, Sammy's 131.
    pub(crate) fn energy_full(&self) -> i16 {
        if self.is_sammy() { crate::sammy::ENERGY_FULL } else { ENERGY_FULL }
    }
}

impl Game {
    pub fn new(scripts: Vec<Script>, seed: u32) -> Game {
        Game {
            scripts,
            ending_widths: Vec::new(),
            level: Level::default(),
            robot: Robot::default(),
            rng: Random::new(seed),
            previous_level: 0,
            arrival: 0,
            playing: false,
            paused: false,
            ticks_per_frame: 2,
            gravity: 0.2,
            keys: [b'a' as i16, b'd' as i16, b's' as i16, b'w' as i16, b' ' as i16, b'q' as i16],
            aim_enabled: true,
            screen_height: 480,
            sound_channels: [-1, -1],
            mouse: (0, 0),
            mouse_before: (0, 0),
            jump_kept: false,
            b54e: false,
            keymap: [0; 16],
            keymap_before: [0; 16],
            key_kept: crate::input::NO_KEY,
            menu: None,
            scratch: Rect::default(),
            ending: Default::default(),
            warp_used: false,
            hook_rect: Rect::default(),
            rotor_rect: Rect::default(),
            note_shown: None,
            note_index: 0,
            sequence: 0,
            scratch2: Rect::default(),
            scratch3: Rect::default(),
            wire_hooked: 0,
            bonus: crate::bonus::Bonus::default(),
            sounds: Vec::new(),
            game_over: false,
            cheated: false,
            sprites: Vec::new(),
            cheat_now: 0,
            cheat_last: 0,
            movie: None,
            finished: false,
            frame_mouse: (0, 0),
            unported: None,
            picture: Vec::new(),
            sammy_picture: Vec::new(),
            picture_serial: 0,
            stamps: Vec::new(),
            count_deaths: false,
            fix_crawler: false,
            fix_witch_dodge: false,
            easy_pickup: false,
            deaths: 0,
            level_frames: 0,
            level_deaths: 0,
            run: None,
            frames: 0,
        }
    }

    pub(crate) fn sound(&mut self, id: i16, priority: i16) {
        self.sounds.push(Sound { id, priority });
    }

    pub(crate) fn unported(&mut self, what: impl Into<String>) {
        if self.unported.is_none() {
            self.unported = Some(what.into());
        }
    }

    /// File > New Game (seg2:0x13ba): a hidden teleporter into level 1,
    /// teleporter 1, platform 1.
    pub fn new_game(&mut self, input: &Input) {
        // seg5:0x4ea2(1, x 0, platform 0, dest 1, arrival 1, its platform 1)
        self.new_game_to(1, input);
    }

    /// New Game, but into any level: the hidden teleporter of seg2:0x13ba
    /// leads to `level`, its teleporter 1 on platform 1. Not a path of the
    /// original's menus; the frame runner (`re/tools/emu_frame.py
    /// start_level`) does the same for scenarios.
    pub fn start_level(&mut self, level: i16, input: &Input) {
        self.new_game_to(level, input);
    }

    fn new_game_to(&mut self, level: i16, input: &Input) {
        if self.is_sammy() {
            return self.sammy_new_game(level, input);
        }
        self.deaths = 0;
        self.frames = 0;
        self.ticks_per_frame = 2;
        self.gravity = 0.2;
        self.level.number = 5;
        self.previous_level = 0;
        self.playing = true;
        let t = &mut self.level.teleporters[1];
        t.platform = 0;
        t.active = true;
        t.dest = level;
        t.arrive = 1;
        t.arrive_platform = 1;
        self.robot_init();
        self.teleport(1, input.mouse);
    }

    /// seg1:0x56f0
    fn robot_reset(&mut self) {
        let r = &mut self.robot;
        r.energy_shown = -100;
        r.score_shown = -1;
        r.aim_before = -1;
        r.w2a = -1;
        r.w8c = 0;
        for i in 1..=10 {
            r.a[i] = false;
        }
    }

    /// seg1:0x57a0: one of the five flags by `mode`.
    pub(crate) fn set_mode_flags(&mut self) {
        let r = &mut self.robot;
        r.mode_flags = [false; 5];
        let flag = match r.mode {
            1 => Some(1),
            2 => Some(0),
            3 => Some(3),
            4 => Some(2),
            5 => Some(4),
            _ => None,
        };
        if let Some(f) = flag {
            r.mode_flags[f] = true;
        }
    }

    /// seg1:0x5736
    fn robot_init(&mut self) {
        self.robot_reset();
        self.robot.dying = false;
        self.robot.throwing = false;
        self.robot.mode = 1;
        self.set_mode_flags();
        let r = &mut self.robot;
        r.energy = ENERGY_FULL;
        r.score = 0;
        r.lives = 3;
        r.projectiles = 10;
        for i in 1..=10 {
            r.b[i] = (true, 1);
        }
        r.aim = 2;
    }

    /// seg2:0x1222: through teleporter `i` of the current level (without
    /// the fades, the pattern and the drawing).
    pub fn teleport(&mut self, i: usize, mouse: (i16, i16)) {
        let t = self.level.teleporters[i];
        if t.dest == 0 {
            self.unported("teleporter without destination: the end of the game");
            return;
        }
        let lives = self.robot.lives;
        self.robot_reset();
        let (arrive, arrive_platform) = (t.arrive, t.arrive_platform);
        if t.dest != self.previous_level {
            self.previous_level = self.level.number;
        }
        let dest = t.dest;
        // the level is built twice: seg5:0 here, and again by seg2:0x53e
        // after clearing (seg1:0x55de) - the random numbers are drawn twice
        self.build(dest);
        self.robot.lives = lives;
        self.status_bar(false);
        self.level.clear();
        self.build(dest);
        self.picture = crate::draw::still_parts(&mut self.level);
        self.picture_serial = self.picture_serial.wrapping_add(1);
        self.stamps.push(Stamp::Level);
        self.level_frames = 0;
        self.level_deaths = 0;
        self.level.prepare_movers();
        self.place(arrive, arrive_platform);
        self.arrival = arrive;
        self.mouse = (mouse.1, mouse.0);
        self.mouse_before = self.mouse;
        self.robot.lives = lives;
    }

    fn build(&mut self, number: i16) {
        let script = self.scripts[(number - 1) as usize].clone();
        let previous = self.previous_level;
        let mut rng = self.rng.clone();
        self.level.build(&script, previous, &mut rng);
        self.rng = rng;
    }

    /// seg1:0x5530: the robot appears under teleporter `t` on platform `p`.
    pub fn place(&mut self, t: i16, p: i16) {
        let dome = self.level.teleporters[t as usize].rect;
        self.level.teleporters[t as usize].used = true;
        let y = self.level.platforms[p as usize].y;
        let r = &mut self.robot;
        r.platform = p;
        r.state = 1;
        r.sub = 1;
        r.rect = Rect::set(dome.left + 6, y, dome.left + 18, y);
        r.old_rect = r.rect;
        r.mode = 1;
        self.set_mode_flags();
        self.robot.facing_right = self.robot.rect.right < 250;
    }

    /// One pass of the main loop (seg5:0x6b80) while playing.
    pub fn frame(&mut self, input: &Input) {
        self.sounds.clear();
        self.stamps.clear();
        self.run = None;
        self.menu = None;
        self.movie = None;
        self.frame_mouse = input.mouse;
        self.sound_channels = input.sound_channels;
        self.input(input);
        if self.paused || !self.playing {
            return;
        }
        self.level_frames = self.level_frames.saturating_add(1);
        self.frames += 1;
        if self.is_sammy() {
            return self.sammy_frame(input);
        }
        self.status_bar(true);
        // seg3:0x948: the sprite queue is cleared
        self.sprites.clear();
        if self.robot.state == 13 && self.robot.dying {
            self.robot.state = 15;
        }
        self.death_check();
        self.robot_frame();
        if self.playing {
            // seg3:0xd38 movers, 0x40ba enemies, 0xbbe/0xcdc/0xc28 sprite
            // queue, 0xede the projectile hitting enemies, 0x106c
            // projectile, 0x6b8 drawing (the frontend's)
            self.movers();
            self.enemies();
            self.robot_sprite();
            // seg3:0xcdc: the movers into the sprite queue; rect = rect2
            for k in 1..=5 {
                let m = self.level.movers[k];
                if m.active {
                    self.sprites.push(Sprite { sheet: Sheet::Mover, source: m.source, dest: m.rect2, old: m.rect, id: 10 + k as u16 });
                    self.level.movers[k].rect = m.rect2;
                }
            }
            self.enemy_sprites();
            self.projectile_hits();
            self.projectile();
            self.aim(input);
        }
    }

    /// seg2:0x14f0(sound): the status bar. Its drawing is the frontend's;
    /// these are the rules inside it (seg2:0x16b8, 0x17c8, 0x1988, 0x15e6).
    pub(crate) fn status_bar(&mut self, sound: bool) {
        let full = self.energy_full();
        let sammy = self.is_sammy();
        let r = &mut self.robot;
        // energy bar: 0..114 (Sammy 131; but -100 stays), then shown
        if r.energy > full {
            r.energy = full;
        }
        if r.energy < 0 && r.energy != -100 {
            r.energy = 0;
        }
        if sammy {
            // CODE 2 0x569a: +0x10 at -5 is set to 0 by the energy bar
            if r.sammy.w10 == -5 {
                r.sammy.w10 = 0;
            }
            // CODE 2 0x5564: the fuel, 0..655 (but -100 stays)
            if r.sammy.fuel > 655 {
                r.sammy.fuel = 655;
            }
            if r.sammy.fuel < 0 && r.sammy.fuel != -100 {
                r.sammy.fuel = 0;
            }
            r.sammy.fuel_shown = r.sammy.fuel;
        }
        r.energy_shown = r.energy;
        // score: an extra life when passing 10 000 and 20 000 only
        let mut extra = false;
        if r.score_shown != r.score {
            if (r.score >= 10_000 && r.score_shown < 10_000) || (r.score >= 20_000 && r.score_shown < 20_000 && r.score_shown != -1) {
                r.lives += 1;
                extra = true;
            }
            r.score_shown = r.score;
        }
        // projectiles
        r.w8c = r.projectiles;
        // lives (`-0xd06` shown): at most 4; an odd reset when the shown
        // value is negative (seg2:0x163e; Sammy's CODE 2 0x5502 without
        // Quagmire's exception for -1 with 3 lives) - seg2:0x1222 (CODE 2
        // 0x4fa6) restores the lives around it
        if r.w2a != r.lives && r.w2a <= r.lives {
            if r.w2a < 0 && (sammy || !(r.w2a == -1 && r.lives == 3)) {
                r.w2a = 0;
                r.lives = 0;
            }
            if r.lives > 4 {
                r.lives = 4;
                r.w2a = 0;
            }
        }
        r.w2a = r.lives;
        if extra && sound {
            self.sound(412, 28);
        }
    }

    /// seg2:0x141e: a life lost - the robot appears again at the
    /// teleporter it last came out of; with no lives left the game is over.
    pub(crate) fn life_lost(&mut self) {
        if self.count_deaths {
            // a death costs nothing: the lives stay as they are
            self.deaths = self.deaths.saturating_add(1);
            self.level_deaths = self.level_deaths.saturating_add(1);
            self.robot.lives += 1;
        }
        self.robot.lives -= 1;
        if self.robot.lives == -1 {
            // waits until the sound channels are quiet, plays 416 (Sammy
            // 452), fades, shows the title: the frontend's part
            self.sound(if self.is_sammy() { 452 } else { 416 }, 13);
            // seg1:0x552e: the window copied into the offscreen (before the
            // fade and the title); Sammy's (CODE 2 0x52d4) fills its 640 x
            // 480 window black first
            let all = if self.is_sammy() { Rect::new(0, 0, 480, 640) } else { Rect::new(0, 0, 364, 512) };
            if self.is_sammy() {
                self.stamps.push(Stamp::Fill { to: Surface::Window, rect: all });
            }
            self.stamps.push(Stamp::Copy { from: Source::Window, to: Surface::Offscreen, src: all, dst: all });
            self.playing = false;
            self.robot.state = 0;
            self.game_over = true;
            return;
        }
        let r = &mut self.robot;
        r.projectiles = 10;
        for i in 1..=10 {
            r.b[i] = (true, 1);
        }
        r.aim = 2;
        r.sub = 1;
        r.state = 1;
        if self.level.title == crate::level::Title::Sammy {
            // CODE 2 0x5284: no helicopter, hook or invincibility left
            let s = &mut r.sammy;
            s.wc = 0;
            s.we = 0;
            s.b12 = false;
            s.w10 = 0;
            s.ba = false;
            s.bb = false;
            s.b4 = false;
            s.b5 = false;
            r.energy = crate::sammy::ENERGY_FULL;
            r.dying = false;
            let t = self.arrival;
            let p = self.level.teleporters[t as usize].platform;
            return self.sammy_place(t, p);
        }
        r.energy = ENERGY_FULL;
        r.dying = false;
        let t = self.arrival;
        let p = self.level.teleporters[t as usize].platform;
        self.place(t, p);
    }

    /// seg2:0x4cc4
    pub(crate) fn death_check(&mut self) {
        let r = &mut self.robot;
        if r.energy <= 0 && !r.dying {
            r.dying = true;
            if r.state == 0 {
                r.state = 30;
                r.sub = 1;
                self.sound(410, 20);
            }
            if self.robot.state == 40 {
                self.robot.state = 41;
            }
        }
        if self.robot.state == 0 && self.robot.dying {
            self.robot.state = 30;
            self.sound(410, 20);
        }
    }

    /// seg2:0x79a4
    pub(crate) fn robot_frame(&mut self) {
        self.robot_states();
        if self.is_sammy() {
            // CODE 6 0x720c: Sammy's walls and the hook
            self.walls_sammy();
            self.hook();
        } else {
            self.walls();
        }
        let r = &self.robot;
        let hurt = r.energy < r.energy_shown && r.state != 45 && !(r.state == 10 && r.sub == 3);
        if hurt && self.playing {
            self.sound(415, 7);
        }
        if self.robot.state == 0 {
            self.robot.rect.right = self.robot.rect.left + 12;
        }
    }

    /// seg2:0x78c2: a wall (8 px wide for the robot, any kind) pushes the
    /// robot out by the way it faces (facing right: to the wall's left
    /// edge) - not in a roll's first frames (state 5 up to sub-state 5).
    /// The SectRect's result (`-0xe7e`) is read by nobody.
    fn walls(&mut self) {
        if !self.playing || self.robot.mode == 5 {
            return;
        }
        for i in 1..=10 {
            let w = self.level.walls[i];
            if !w.active {
                continue;
            }
            self.scratch = Rect::set(w.x, w.y1, w.x + 8, w.y2);
            let wall = self.scratch;
            if !crate::input::sect(self.robot.rect, wall) {
                continue;
            }
            if self.robot.state != 5 || self.robot.sub > 5 {
                let r = &mut self.robot.rect;
                let d = if self.robot.facing_right { wall.left - r.right } else { wall.right - r.left };
                r.left += d;
                r.right += d;
            }
        }
    }

    /// seg3:0x96c(sub): the arrival dome's lights while the robot appears:
    /// per used teleporter a scan line and two blinking lights into the
    /// window, at 43 the dome stamped again (window and offscreen). Sammy's
    /// (CODE 3 0xd0e) looks at all five, and a dome with the builder's byte
    /// (+2) has its own scan line and picture in the sheet; it also types
    /// the level's password into the status bar, which the port leaves out
    /// (no passwords).
    pub(crate) fn dome_lights(&mut self, sub: i16) {
        let mut d7 = sub;
        let count = if self.is_sammy() { 5 } else { 3 };
        for i in 1..=count {
            if d7 > 43 || !self.level.teleporters[i].used {
                continue;
            }
            self.b54e = false;
            if d7 == 2 {
                self.sound(398, 12);
            }
            if d7 == 43 {
                self.level.teleporters[i].used = false;
            }
            let t = self.level.teleporters[i].rect;
            let own = self.is_sammy() && self.level.teleporters[i].p2 != 0;
            d7 %= 11;
            let src = if own { Rect::set(30, d7 + 19, 55, d7 + 20) } else { Rect::set(0, d7 + 33, 25, d7 + 34) };
            let dst = Rect::set(t.left + 1, t.top + 16, t.left + 26, t.top + 17);
            self.stamps.push(Stamp::Copy { from: Source::Small, to: Surface::Window, src, dst });
            d7 %= 3;
            let light = Rect::set([34, 30, 26][d7 as usize], 40, [37, 33, 29][d7 as usize], 45);
            for dx in [0, 12] {
                let dst = Rect::set(t.left + 6 + dx, t.top + 8, t.left + 9 + dx, t.top + 13);
                self.mask_small(Surface::Window, light, dst);
            }
            if !self.level.teleporters[i].used {
                let dome = if own { Rect::set(30, 0, 57, 18) } else { Rect::set(0, 46, 27, 64) };
                self.mask_small(Surface::Window, dome, t);
                self.mask_small(Surface::Offscreen, dome, t);
            }
        }
    }

    /// CopyMask from PICT 132 through its mask, the same rect for both.
    pub(crate) fn mask_small(&mut self, to: Surface, src: Rect, dst: Rect) {
        self.stamps.push(Stamp::Mask { from: Source::Small, mask: Source::SmallMask, to, src, mask_rect: src, dst });
    }

    /// seg1:0x6efe(i, src, dst): enemy i's picture stamped into the window
    /// and the offscreen through its mask.
    pub(crate) fn stamp_enemy(&mut self, i: usize, src: Rect, dst: Rect) {
        let k = self.level.enemies[i].kind;
        for to in [Surface::Window, Surface::Offscreen] {
            self.stamps.push(Stamp::Mask { from: Source::Enemy(k), mask: Source::EnemyMask(k), to, src, mask_rect: src, dst });
        }
    }

    /// seg3:0xd38: the movers move and turn at the ends of their range; the
    /// robot steps on (mode 4, "platform" = the mover) or off (mode 1).
    pub(crate) fn movers(&mut self) {
        for i in 1..=5 {
            let mut m = self.level.movers[i];
            if !m.active {
                continue;
            }
            let v = m.speed;
            if m.horizontal {
                m.rect2.left += v;
                m.rect2.right += v;
                if m.rect2.right >= m.to || m.rect2.left <= m.from {
                    m.speed = -m.speed;
                }
            } else {
                m.rect2.top += v;
                m.rect2.bottom += v;
                if m.rect2.bottom >= m.to || m.rect2.top <= m.from {
                    m.speed = -m.speed;
                }
            }
            self.level.movers[i] = m;
            let r = self.robot.rect;
            let feet = Rect::set(r.left + 3, r.bottom - m.speed - 2, r.right - 3, r.bottom + 2);
            self.scratch = feet;
            if crate::input::sect(feet, m.rect2) {
                self.robot.mode = 4;
                self.set_mode_flags();
                self.robot.platform = i as i16;
                // Sammy (CODE 3 0x1ada): flying up past a horizontal mover
                // (the up key held) it is not set on it
                let up = self.key_down(self.keys[3]);
                let passing = self.is_sammy() && self.robot.sammy.ba && m.horizontal && up;
                if !passing {
                    let h = self.robot.rect.bottom - self.robot.rect.top;
                    self.robot.rect.bottom = m.rect2.top;
                    self.robot.rect.top = self.robot.rect.bottom - h;
                }
            }
            if self.robot.platform == i as i16 && self.robot.mode_flags[2] {
                let r = self.robot.rect;
                let feet = Rect::set(r.left + 2, r.bottom - 5, r.right - 2, r.bottom + 2);
                let on = crate::input::sect(feet, m.rect2);
                self.scratch = if on { intersection(feet, m.rect2) } else { Rect::default() };
                if !on {
                    self.robot.mode = 1;
                }
                self.set_mode_flags();
            }
        }
    }

    /// seg3:0xbbe: the robot into the sprite queue. Facing left, its source
    /// rect is mirrored in the 397 px wide sheet (seg3:0xb88) - and kept so
    /// in the robot's record; then the rect becomes last frame's rect.
    fn robot_sprite(&mut self) {
        let r = &mut self.robot;
        if !r.facing_right {
            let w = r.source.right - r.source.left;
            r.source.left = 397 - r.source.right;
            r.source.right = r.source.left + w;
        }
        let sheet = if r.facing_right { Sheet::RobotRight } else { Sheet::RobotLeft };
        let sprite = Sprite { sheet, source: r.source, dest: r.rect, old: r.old_rect, id: 0 };
        r.old_rect = r.rect;
        self.sprites.push(sprite);
    }

    /// seg5:0x5e7a: the mouse sets the aim while the robot aims.
    pub(crate) fn aim(&mut self, input: &Input) {
        if self.robot.state != 13 {
            return;
        }
        self.mouse = (input.mouse.1, input.mouse.0);
        if self.robot.mode == 5 || !self.aim_enabled {
            return;
        }
        let r = &mut self.robot;
        r.aim_before = r.aim;
        let band = self.screen_height / 17;
        let v = self.mouse.0;
        let mut target = 17;
        for k in 1..=16 {
            if band * k - 50 > v {
                target = k;
                break;
            }
        }
        r.aim = target;
        if (r.aim - r.aim_before).abs() > 1 {
            r.aim = if r.aim > r.aim_before { r.aim_before + 1 } else { r.aim_before - 1 };
        }
        r.aim = r.aim.clamp(1, 17);
        if aim_group(r.aim) != aim_group(r.aim_before) {
            r.state = if r.aim > r.aim_before { 17 } else { 16 };
        }
        self.mouse_before = self.mouse;
    }
}

/// seg5:0x5e0c: the aim's arm position, 1..5 (0 outside 1..17).
pub fn aim_group(aim: i16) -> i16 {
    match aim {
        1..=3 => 1,
        4..=7 => 2,
        8..=11 => 3,
        12..=14 => 4,
        15..=17 => 5,
        _ => 0,
    }
}

/// QuickDraw `SectRect`'s result (empty: all 0).
pub(crate) fn intersection(a: Rect, b: Rect) -> Rect {
    let r = Rect::new(a.top.max(b.top), a.left.max(b.left), a.bottom.min(b.bottom), a.right.min(b.right));
    if r.top >= r.bottom || r.left >= r.right { Rect::default() } else { r }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With the ports' rules a death is counted and costs no life: no game
    /// over even with no lives left; without them the original's game over.
    #[test]
    fn deaths_instead_of_lives() {
        let mut game = Game::new(Vec::new(), 1);
        game.robot.lives = 0;
        game.count_deaths = true;
        game.life_lost();
        assert_eq!((game.deaths, game.robot.lives, game.game_over), (1, 0, false));
        game.count_deaths = false;
        game.life_lost();
        assert_eq!((game.deaths, game.robot.lives, game.game_over), (1, -1, true));
    }
}
