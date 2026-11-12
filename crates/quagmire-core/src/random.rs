//! Random numbers as the original draws them: the Toolbox `Random`
//! (QuickDraw's Park-Miller generator on `randSeed`) and the game's
//! `rand(n)` (seg1:0x530e).

/// QuickDraw's random generator.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Random {
    pub seed: u32,
}

impl Random {
    pub fn new(seed: u32) -> Random {
        Random { seed }
    }

    /// Toolbox `Random`: randSeed := randSeed · 16807 mod (2³¹ − 1); the
    /// result is its low word, with -32768 turned into 0.
    pub fn toolbox(&mut self) -> i16 {
        self.seed = ((self.seed as u64 * 16807) % 0x7FFF_FFFF) as u32;
        let v = (self.seed & 0xFFFF) as u16 as i16;
        if v == i16::MIN { 0 } else { v }
    }

    /// seg1:0x530e `rand(n)`: `abs(Random) · n div 32768 + 1`, 1..n.
    pub fn rand(&mut self, n: i16) -> i16 {
        let v = (self.toolbox() as i32).abs();
        ((v * n as i32) / 32768 + 1) as i16
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rand_stays_in_range() {
        let mut r = Random::new(1);
        for _ in 0..10_000 {
            let v = r.rand(12);
            assert!((1..=12).contains(&v));
        }
    }

    #[test]
    fn the_first_toolbox_values_from_seed_one() {
        // seeds 16807 and 16807² mod (2³¹ − 1) = 282475249 = 0x10D63AF1
        let mut r = Random::new(1);
        assert_eq!(r.toolbox(), 16807);
        assert_eq!(r.seed, 16807);
        assert_eq!(r.toolbox(), 0x3AF1);
        assert_eq!(r.seed, 282_475_249);
    }
}
