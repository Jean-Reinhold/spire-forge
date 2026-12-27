//! A small PCG32 generator.
//!
//! The game owns its generator, because a stored run must go on the same way after an
//! update of a library.

use serde::{Deserialize, Serialize};

const STEP: u64 = 6_364_136_223_846_793_005;
const STREAM: u64 = 1_442_695_040_888_963_407;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut rng = Self { state: seed.wrapping_add(STREAM) };
        rng.next_u32();
        rng
    }

    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(STEP).wrapping_add(STREAM);
        let mixed = (((old >> 18) ^ old) >> 27) as u32;
        mixed.rotate_right((old >> 59) as u32)
    }

    /// Splits off a generator, so that one system cannot shift the rolls of another.
    #[must_use]
    pub fn fork(&mut self) -> Self {
        let high = u64::from(self.next_u32());
        Self::new((high << 32) | u64::from(self.next_u32()))
    }

    /// An index in `0..count`. `count` must not be zero.
    pub fn below(&mut self, count: usize) -> usize {
        ((u64::from(self.next_u32()) * count as u64) >> 32) as usize
    }

    /// A number from `low` to `high`, both included.
    pub fn between(&mut self, low: i32, high: i32) -> i32 {
        low + self.below((high - low + 1) as usize) as i32
    }

    /// True in `percent` of 100 cases.
    pub fn percent(&mut self, percent: i32) -> bool {
        self.between(0, 99) < percent
    }

    pub fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())]
    }

    /// One of the items, chosen in proportion to its weight.
    pub fn weighted<T: Copy>(&mut self, items: &[(T, u32)]) -> T {
        let total: u32 = items.iter().map(|(_, weight)| weight).sum();
        let mut roll = self.below(total as usize) as u32;
        for (item, weight) in items {
            if roll < *weight {
                return *item;
            }
            roll -= weight;
        }
        items[items.len() - 1].0
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            items.swap(last, self.below(last + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_decide_how_often_an_item_comes() {
        let mut rng = Rng::new(7);
        let mut seen = [0; 3];
        for _ in 0..10_000 {
            seen[rng.weighted(&[(0, 0), (1, 1), (2, 3)])] += 1;
        }
        assert_eq!(seen[0], 0);
        assert!((2_300..2_700).contains(&seen[1]), "{seen:?}");
    }

    #[test]
    fn a_shuffle_reaches_every_order() {
        let mut rng = Rng::new(1);
        let mut orders = std::collections::BTreeSet::new();
        for _ in 0..500 {
            let mut items = [1, 2, 3, 4];
            rng.shuffle(&mut items);
            orders.insert(items);
        }
        assert_eq!(orders.len(), 24);
    }

    #[test]
    fn between_includes_both_ends() {
        let mut rng = Rng::new(3);
        let rolls: std::collections::BTreeSet<i32> = (0..500).map(|_| rng.between(2, 5)).collect();
        assert_eq!(rolls.into_iter().collect::<Vec<_>>(), [2, 3, 4, 5]);
    }
}
