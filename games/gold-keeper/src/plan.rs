//! The seeded plan of a sortie, the random generator behind it, and the gold formula.

/// A small 64-bit seeded random generator (SplitMix64), written here so that the crate needs
/// no outside crate.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A whole number in `lo..=hi`.
    pub fn range_inclusive(&mut self, lo: u32, hi: u32) -> u32 {
        let span = u64::from(hi - lo) + 1;
        lo + (self.next_u64() % span) as u32
    }

    /// A number in `0.0..1.0`, evenly spread.
    pub fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The plan of one sortie. It depends on the match seed and the sortie number only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    /// Sortie number, starting at 1.
    pub sortie: u32,
    /// Camp timer at which the warning first shows.
    pub warning: u32,
    /// Ticks from the warning to the hunter's arrival.
    pub approach: u32,
    /// Camp timer at which the hunter arrives (warning + approach).
    pub arrival: u32,
    /// Direction angle in degrees, in -70.0..=70.0. Kept in the plan; the play view does not
    /// use it.
    pub angle_deg: f64,
    /// Warning strength, used by the drawing.
    pub strength: f64,
}

/// Warning tick range of the first sortie.
pub const FIRST_WARNING: (u32, u32) = (180, 240);
/// Warning tick range of every later sortie.
pub const LATER_WARNING: (u32, u32) = (180, 420);
/// Approach range, from the warning to the arrival.
pub const APPROACH: (u32, u32) = (84, 156);

impl Plan {
    /// Make the plan of sortie `sortie` (1 is the first) for the match seed `seed`.
    pub fn new(seed: u64, sortie: u32) -> Self {
        assert!(sortie >= 1, "sorties are counted from 1");
        // Mix the sortie number into the seed so that each sortie draws its own numbers.
        let mixed = seed ^ u64::from(sortie).wrapping_mul(0xD6E8_FEB8_6659_FD93);
        let mut rng = SplitMix64::new(mixed);
        // Warm up once so that seeds close to each other drift apart.
        rng.next_u64();
        let (lo, hi) = if sortie == 1 { FIRST_WARNING } else { LATER_WARNING };
        let warning = rng.range_inclusive(lo, hi);
        let approach = rng.range_inclusive(APPROACH.0, APPROACH.1);
        let angle_deg = -70.0 + 140.0 * rng.unit();
        let strength = (1.0 - 0.14 * f64::from(sortie - 1)).max(0.22);
        Self {
            sortie,
            warning,
            approach,
            arrival: warning + approach,
            angle_deg,
            strength,
        }
    }
}

/// Gold carried after `camp_ticks` ticks in the camp: floor(4 t + 1.5 t^2) with
/// t = camp_ticks / 60. Computed in whole numbers: (k^2 + 160 k) / 2400.
pub fn gold_at(camp_ticks: u32) -> u32 {
    let k = u64::from(camp_ticks);
    ((k * k + 160 * k) / 2400) as u32
}
