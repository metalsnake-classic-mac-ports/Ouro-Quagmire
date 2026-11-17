//! Sammy's bonus (CODE 3 0x0, called at the end of the enemies' sprites,
//! CODE 3 0x188e): now and then something flies diagonally down across the
//! window; touching it or hitting it with a projectile gives one of three
//! bonuses. Quagmire has nothing like it.
//!
//! Globals: `-0x4ba` flying, `-0x4b9` taken, `-0x4b8` the bonus (1-3),
//! `-0x4b6` dy, `-0x4b4` dx, `-0x4b2` the animation step (1-22),
//! `-0x4b0` a step counter nothing reads, `-0x4aa` the rect, `-0x4a2`
//! last frame's rect, `-0x49a` the source rect in picture 220 (mask 221:
//! 47 x 351, a column of 16 x 16 steps per bonus), `-0x490` the budget.

use crate::game::{Game, Sheet, Sprite};
use crate::ladder::grow;
use crate::rect::Rect;

/// The bonus's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bonus {
    /// `-0x4ba`
    pub flying: bool,
    /// `-0x4b9`: given already (it flies on, but gives nothing more)
    pub taken: bool,
    /// `-0x4b8`: 1 lives, 2 projectiles and points, 3 invincibility
    pub kind: i16,
    /// `-0x4b4`, `-0x4b6`
    pub dx: i16,
    pub dy: i16,
    /// `-0x4b2`: the animation step, 1-22
    pub step: i16,
    /// `-0x4b0`
    pub steps: i16,
    /// `-0x4aa`, `-0x4a2`, `-0x49a`
    pub rect: Rect,
    pub old_rect: Rect,
    pub source: Rect,
    /// `-0x490`: 100 at New Game, + 150 each time the bonus comes; it comes
    /// only below 400, so twice a game
    pub budget: i16,
}

/// The sprite queue's id of the bonus (see [`Sprite::id`]).
pub const BONUS_SPRITE: u16 = 40;

impl Game {
    /// CODE 3 0x0: the bonus's frame.
    pub(crate) fn bonus(&mut self) {
        if self.bonus.flying {
            self.bonus_flies();
        } else if self.bonus.budget < 400 && self.robot.state != 55 {
            self.bonus_comes();
        }
    }

    /// CODE 3 0x10-0x186: it moves, is shown, leaves the window, is taken.
    fn bonus_flies(&mut self) {
        let b = &mut self.bonus;
        // CODE 1 0x6134 adds its arguments to left, top, right, bottom
        let (dx, dy) = (b.dx, b.dy);
        grow(&mut b.rect, dx, dy, dx, dy);
        if b.step > 22 {
            b.step = 1;
        }
        let column = (b.kind - 1) * 16;
        let row = (b.step - 1) * 16;
        b.source = Rect::set(column, row, column + 15, row + 15);
        let sprite = Sprite { sheet: Sheet::Bonus, source: b.source, dest: b.rect, old: b.old_rect, id: BONUS_SPRITE };
        b.old_rect = b.rect;
        b.step += 1;
        b.steps += 1;
        self.sprites.push(sprite);
        let b = &mut self.bonus;
        if (b.rect.left > 640 && b.dx > 0) || (b.rect.right < 0 && b.dx < 0) {
            b.flying = false;
        }
        // a projectile in flight on it (the intersection goes to `-0x26ea`)
        let rect = self.bonus.rect;
        let mut shot = false;
        for p in &self.robot.sammy.shots[1..=5] {
            if p.active && crate::input::sect(p.rect, rect) {
                shot = true;
            }
        }
        let touched = crate::input::sect(self.robot.rect, rect);
        if !self.bonus.taken && (touched || shot) {
            self.bonus.taken = true;
            match self.bonus.kind {
                1 => self.robot.lives = 4,
                2 => {
                    self.robot.projectiles = 20;
                    self.robot.score += 5000;
                    // the status bar draws the count again
                    self.robot.w8c = 0;
                }
                3 => {
                    self.robot.sammy.b12 = true;
                    self.robot.sammy.w10 = 4000;
                    self.robot.energy = crate::sammy::ENERGY_FULL;
                }
                _ => {}
            }
            self.sound(431, 2);
        }
    }

    /// CODE 3 0x18a-0x276: it comes when projectile 1 flies right while
    /// projectile 2 flies left, or else at rand(100) = 7 and rand(100) =
    /// 24 (both drawn every frame: Pascal's `and` and `or` take all their
    /// operands), from a random x above the window, towards the middle.
    fn bonus_comes(&mut self) {
        let shots = &self.robot.sammy.shots;
        let crossing = shots[1].active && shots[1].dx > 0 && shots[2].active && shots[2].dx < 0;
        let first = self.rng.rand(100) == 7;
        let second = self.rng.rand(100) == 24;
        if !(crossing || (first && second)) {
            return;
        }
        let x = self.rng.rand(655) - 15;
        let b = &mut self.bonus;
        b.budget += 150;
        b.flying = true;
        b.rect = Rect { top: -15, left: x, bottom: 0, right: x + 15 };
        b.dx = if x < 320 { 3 } else { -3 };
        b.dy = 3;
        b.step = 1;
        b.steps = 1;
        b.taken = false;
        b.old_rect = b.rect;
        self.bonus.kind = self.rng.rand(3);
        self.sound(444, 8);
    }
}
