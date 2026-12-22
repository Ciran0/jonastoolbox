//! A small random generator with identical output on every platform.
//!
//! The server regenerates the trials of a session from its seed to check the answers, so
//! the browser (32-bit WebAssembly) and the server (64-bit) must draw exactly the same
//! numbers. `rand`'s `SmallRng` does not guarantee that; SplitMix64 does.

/// SplitMix64 pseudo-random generator. Not for cryptography; perfect for reproducible
/// exercises.
#[derive(Debug, Clone)]
pub struct SplitMix64(u64);

impl SplitMix64 {
    /// Creates a generator from a seed.
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    /// A generator for trial `index` of the session `seed`: each trial has its own stream,
    /// so a trial does not depend on how many numbers earlier trials used.
    pub fn for_trial(seed: u64, index: usize) -> Self {
        let mut mix = Self(seed ^ (index as u64).wrapping_mul(0xD1B5_4A32_D192_ED03));
        Self(mix.next_u64())
    }

    /// Next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n` (`n` > 0; the tiny modulo bias is irrelevant here).
    pub fn below(&mut self, n: u32) -> u32 {
        (self.next_u64() % u64::from(n.max(1))) as u32
    }

    /// True with probability `percent`/100.
    pub fn chance(&mut self, percent: u32) -> bool {
        self.below(100) < percent
    }

    /// `count` distinct numbers of `0..n`, in random order (`count` ≤ `n`).
    pub fn distinct(&mut self, n: u32, count: usize) -> Vec<u32> {
        let mut pool: Vec<u32> = (0..n).collect();
        // Partial Fisher-Yates shuffle.
        let count = count.min(pool.len());
        for i in 0..count {
            let j = i + self.below((pool.len() - i) as u32) as usize;
            pool.swap(i, j);
        }
        pool.truncate(count);
        pool
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn output_is_pinned() {
        // Saved seeds must replay the same trials forever: never change the generator.
        let mut rng = SplitMix64::new(1_234_567);
        assert_eq!(rng.next_u64(), 6_457_827_717_110_365_317);
        assert_eq!(rng.next_u64(), 3_203_168_211_198_807_973);
        let mut t = SplitMix64::for_trial(42, 3);
        let first = t.next_u64();
        assert_eq!(SplitMix64::for_trial(42, 3).next_u64(), first);
        assert_ne!(SplitMix64::for_trial(42, 4).next_u64(), first);
    }

    proptest! {
        #[test]
        fn distinct_numbers_are_distinct_and_in_range(seed: u64, n in 1u32..40, count in 0usize..40) {
            let v = SplitMix64::new(seed).distinct(n, count);
            prop_assert_eq!(v.len(), count.min(n as usize));
            let mut sorted = v.clone();
            sorted.sort_unstable();
            sorted.dedup();
            prop_assert_eq!(sorted.len(), v.len());
            prop_assert!(v.iter().all(|x| *x < n));
        }
    }
}
