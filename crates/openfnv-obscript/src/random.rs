//! Engine-style Mersenne Twister random stream for script primitives.

/// Number of state words in the generator.
const STATE_WORDS: usize = 624;

/// State index that triggers the first clock-seeded draw in retail.
const UNSEEDED_INDEX: u32 = STATE_WORDS as u32 + 1;

/// Fixed seed used until the retail clock-seeding path is reproduced.
// TODO(#467): seed from the engine clock and expose oracle parity for the sequence.
const DEFAULT_SEED: u32 = 1;

/// Multiplier used by the engine's simple seed expansion.
const SEED_MULTIPLIER: u32 = 0x0001_0dcd;

/// Twisting constants selected by the low bit of the combined words.
const TWIST_MATRIX: [u32; 2] = [0, 0x9908_b0df];

/// Deterministic generator matching the engine's Mersenne Twister stream.
pub(crate) struct RandomGenerator {
    /// Generator state words.
    state: [u32; STATE_WORDS],

    /// Next state word to read.
    index: u32,
}

impl Default for RandomGenerator {
    fn default() -> Self {
        Self::with_seed(DEFAULT_SEED)
    }
}

impl RandomGenerator {
    /// Starts the generator from one explicit seed.
    pub(crate) fn with_seed(seed: u32) -> Self {
        let mut generator = Self {
            state: [0; STATE_WORDS],
            index: UNSEEDED_INDEX,
        };
        generator.seed(seed);

        generator
    }

    /// Expands a seed into the generator state.
    fn seed(&mut self, seed: u32) {
        self.state[0] = seed;

        for index in 1..STATE_WORDS {
            self.state[index] = self.state[index - 1].wrapping_mul(SEED_MULTIPLIER);
        }

        self.index = STATE_WORDS as u32;
    }

    /// Draws one value below `bound`, returning zero for a zero bound.
    pub(crate) fn unsigned_below(&mut self, bound: u32) -> u32 {
        if bound == 0 {
            return 0;
        }

        if self.index >= STATE_WORDS as u32 {
            self.twist();
            self.index = 0;
        }

        let value = self.state[self.index as usize];
        self.index += 1;

        if bound == u32::MAX || bound == 0x7fff {
            value & bound
        } else {
            value % bound
        }
    }

    /// Regenerates the state block before the next draw.
    fn twist(&mut self) {
        for index in 0..623 {
            let partner = if index < 227 {
                index + 397
            } else {
                index - 227
            };
            self.twist_word(index, index + 1, partner);
        }

        self.twist_word(623, 0, 396);
    }

    /// Twists one state word using its neighbours.
    fn twist_word(&mut self, index: usize, next: usize, partner: usize) {
        let combined = (self.state[index] & 0x8000_0000) | (self.state[next] & 0x7fff_ffff);
        let constant = TWIST_MATRIX[(combined & 1) as usize];
        self.state[index] = (combined >> 1) ^ self.state[partner] ^ constant;
    }
}

#[cfg(test)]
mod tests {
    use super::RandomGenerator;

    #[test]
    fn seeded_sequence_matches_the_engine_twist() {
        let mut generator = RandomGenerator::with_seed(1);
        let expected = [
            4_285_570_180,
            1_294_850_450,
            4_001_963_888,
            2_925_490_134,
            796_127_836,
        ];

        for value in expected {
            assert_eq!(generator.unsigned_below(u32::MAX), value);
        }

        let mut percent = RandomGenerator::with_seed(1);
        let expected_percent = [80, 50, 88, 34, 36];

        for value in expected_percent {
            assert_eq!(percent.unsigned_below(100), value);
        }

        assert_eq!(percent.unsigned_below(0), 0);
    }
}
