//! Small seeded random generator (SplitMix64).
//! Own code, so replays stay exact across crate updates.

#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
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

    /// A value in 0..n. `n` must be greater than 0.
    pub fn below(&mut self, n: u32) -> u32 {
        assert!(n > 0, "Rng::below needs n > 0");
        (self.next_u64() % n as u64) as u32
    }

    /// A roll in 0..100, for hit chances.
    pub fn percent(&mut self) -> u32 {
        self.below(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_values() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }
}
