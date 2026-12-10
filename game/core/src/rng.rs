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

    /// Shuffles `v` in place (Fisher–Yates with `below`). Uses `len - 1` values for `len >= 2`.
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i as u32 + 1) as usize;
            v.swap(i, j);
        }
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

    #[test]
    fn shuffle_is_a_seeded_permutation() {
        let shuffled = |seed: u64| {
            let mut v: Vec<u32> = (0..10).collect();
            Rng::new(seed).shuffle(&mut v);
            v
        };
        assert_eq!(shuffled(3), shuffled(3));
        let mut sorted = shuffled(3);
        sorted.sort_unstable();
        assert_eq!(sorted, (0..10).collect::<Vec<_>>());
        assert!((1..5).any(|s| shuffled(s) != shuffled(0)), "the shuffle changes the order");
        // Empty and one-element slices use no values.
        let mut rng = Rng::new(9);
        rng.shuffle::<u32>(&mut []);
        rng.shuffle(&mut [1]);
        assert_eq!(rng.next_u64(), Rng::new(9).next_u64());
    }
}
