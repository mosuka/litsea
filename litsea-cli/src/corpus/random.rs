//! The random choices of the corpus commands.

/// A generator of random numbers (SplitMix64), which gives the same numbers
/// for the same seed on every platform and in every version.
#[derive(Debug, Clone)]
pub(super) struct Random {
    state: u64,
}

impl Random {
    /// Creates the generator of one step of a command.
    ///
    /// # Arguments
    /// * `seed` - The seed the user chose.
    /// * `step` - The name of the step. Steps with the same seed draw
    ///   different numbers, so that one does not choose the lines that the
    ///   other did.
    pub(super) fn new(seed: u64, step: &str) -> Self {
        let mut random = Random { state: seed };
        for byte in step.bytes() {
            random.state = random.next() ^ u64::from(byte);
        }
        random
    }

    /// Returns the next number.
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Returns `true` with the given probability: never for 0, and always
    /// for 1.
    pub(super) fn chance(&mut self, probability: f64) -> bool {
        // 53 bits fill the mantissa of a number in 0.0..1.0.
        const UNIT: f64 = 1.0 / (1u64 << 53) as f64;
        ((self.next() >> 11) as f64 * UNIT) < probability
    }

    /// Returns a number below `n`, which must not be 0.
    pub(super) fn below(&mut self, n: usize) -> usize {
        // The high half of the product, which is below n. The numbers are
        // not equally likely, but for the length of a list the difference
        // is far too small to see.
        ((u128::from(self.next()) * n as u128) >> 64) as usize
    }

    /// Returns one of the items, which must not be empty.
    pub(super) fn choice<'t, T>(&mut self, items: &'t [T]) -> &'t T {
        &items[self.below(items.len())]
    }

    /// Returns the items in a random order.
    pub(super) fn shuffled<T>(&mut self, mut items: Vec<T>) -> Vec<T> {
        let mut result = Vec::with_capacity(items.len());
        while !items.is_empty() {
            let index = self.below(items.len());
            result.push(items.swap_remove(index));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of the reference implementation
    /// (<https://prng.di.unimi.it/splitmix64.c>) for the state 1234567. A
    /// corpus made with a seed must come out the same in every version.
    #[test]
    fn test_numbers_do_not_change() {
        let mut random = Random { state: 1234567 };
        let numbers: Vec<u64> = (0..5).map(|_| random.next()).collect();
        assert_eq!(
            numbers,
            [
                6457827717110365317,
                3203168211198807973,
                9817491932198370423,
                4593380528125082431,
                16408922859458223821,
            ]
        );
    }

    #[test]
    fn test_steps_and_seeds_draw_different_numbers() {
        let draw = |seed, step| {
            let mut random = Random::new(seed, step);
            (0..8).map(|_| random.below(1000)).collect::<Vec<_>>()
        };
        assert_eq!(draw(1, "join"), draw(1, "join"));
        assert_ne!(draw(1, "join"), draw(2, "join"));
        assert_ne!(draw(1, "join"), draw(1, "typeset"));
    }

    #[test]
    fn test_chance() {
        let mut random = Random::new(0, "test");
        assert!((0..1000).all(|_| random.chance(1.0)));
        assert!(!(0..1000).any(|_| random.chance(0.0)));
        let hits = (0..100_000).filter(|_| random.chance(0.25)).count();
        // Five standard deviations, of 137 each.
        assert!((24_315..=25_685).contains(&hits), "{hits}");
    }

    #[test]
    fn test_below_gives_every_number() {
        let mut random = Random::new(0, "test");
        let mut counts = [0usize; 7];
        for _ in 0..70_000 {
            counts[random.below(7)] += 1;
        }
        // Five standard deviations, of 93 each.
        assert!(counts.iter().all(|count| (9_535..=10_465).contains(count)), "{counts:?}");
    }

    #[test]
    fn test_shuffled() {
        let items: Vec<usize> = (0..100).collect();
        let mut random = Random::new(0, "test");
        let shuffled = random.shuffled(items.clone());
        assert_ne!(shuffled, items);
        assert_ne!(shuffled, random.shuffled(items.clone()));
        let mut sorted = shuffled;
        sorted.sort_unstable();
        assert_eq!(sorted, items);
    }
}
