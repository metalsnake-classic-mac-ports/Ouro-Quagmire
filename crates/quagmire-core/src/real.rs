//! The THINK Pascal program's own rounding of a `real` (single) to an
//! integer, seg1:0x4b9c, which every vertical step of a fall goes through:
//! the robot's jumps and falls, the projectile, the bombs, the rockets.

/// seg1:0x4b9c: `t := TRUNC(x)` (seg1:0x1a8: FX2L toward zero, the low
/// word kept), then `x - t` rounded to single and compared with 0.5
/// (FCPX): above it, `t + 1`. So positive values round to the nearest,
/// halves down (0.5 → 0, 0.6 → 1, 2.6 → 3); negative ones are truncated.
///
/// The differential tests long saw a plain truncation: the harness's SANE
/// comparison wrote the condition codes into SR, which Unicorn's m68k does
/// not hand on to the next Bcc (NOTES.md, "TRUNC and ROUND"). The emulated
/// original (level 8's rockets, video 2026-11-12) rounds.
pub(crate) fn round_real(x: f32) -> i16 {
    let t = (x as f64).trunc() as i32 as i16;
    let frac = ((x as f64) - f64::from(t)) as f32;
    if f64::from(frac) > 0.5 { t + 1 } else { t }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The values seg1:0x4b9c gives in Unicorn (with the condition codes
    /// passed on): halves down, negatives truncated.
    #[test]
    fn as_the_original() {
        for (x, want) in [(0.2, 0), (0.4, 0), (0.5, 0), (0.6, 1), (0.8, 1), (1.2, 1), (1.5, 1), (1.6, 2), (2.4, 2), (2.6, 3), (-0.6, 0)] {
            assert_eq!(round_real(x), want, "{x}");
        }
        // 0.2 as a single times 3 is a little over 0.6
        assert_eq!(round_real(((0.2f32 as f64) * 3.0) as f32), 1);
    }
}
