//! Append-only byte buffer that keeps only recently used blocks uncompressed.
//!
//! Built for problems that grow a large, heavily patterned text buffer while only working near a
//! few points in it (typically a read front and the append end, nothing in the middle).
//!
//! Data is split into fixed-size blocks, each LZ4 block-compressed on its own so a single block
//! can be decompressed without touching the rest. A full block is either hot (uncompressed) or
//! cold (compressed). Reading a cold block decompresses just that block, and once more than
//! `MAX_HOT_BLOCKS` full blocks are hot the least recently used one is compressed again. This
//! bounds uncompressed memory to `(MAX_HOT_BLOCKS + 1) * BLOCK_SIZE_BYTES`, the `+ 1` being the
//! partially filled block that is being appended to.

use std::collections::VecDeque;

/// Uncompressed size of every full block. LZ4 only finds matches inside the block being
/// compressed, so small blocks compress poorly, while every cold access pays for decompressing a
/// whole block.
const BLOCK_SIZE_BYTES: usize = 4 * 1024;
/// Full blocks kept uncompressed at once, enough for a few independent work areas.
const MAX_HOT_BLOCKS: usize = 8;

const _: () = assert!(BLOCK_SIZE_BYTES > 0, "BLOCK_SIZE_BYTES must be non-zero");
const _: () = assert!(MAX_HOT_BLOCKS > 0, "MAX_HOT_BLOCKS must be non-zero");

enum Block {
    // Uncompressed
    Hot {
        raw: Vec<u8>,
    },
    /// Compressed
    Cold {
        compressed: Vec<u8>,
    },
}

/// Append-only byte buffer optimised for reading near a few points and appending at the back,
/// not for uniformly random access.
pub struct DynamicCompressedBuffer {
    /// Full blocks in order; block `i` holds bytes `i * BLOCK_SIZE_BYTES..(i + 1) * BLOCK_SIZE_BYTES`.
    blocks: Vec<Block>,
    /// Partially filled block being appended to. Always uncompressed and not counted against
    /// `MAX_HOT_BLOCKS`.
    write_block: Vec<u8>,
    /// Ids of every `Block::Hot` in `blocks`, least recently used at the front.
    hot_lru: VecDeque<usize>,
}

impl Default for DynamicCompressedBuffer {
    fn default() -> Self {
        Self {
            blocks: Vec::new(),
            write_block: Vec::with_capacity(BLOCK_SIZE_BYTES),
            hot_lru: VecDeque::with_capacity(MAX_HOT_BLOCKS),
        }
    }
}

impl DynamicCompressedBuffer {
    /// Number of bytes stored.
    pub fn len(&self) -> usize {
        self.blocks.len() * BLOCK_SIZE_BYTES + self.write_block.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Appends `data`. Filling the block being appended to makes it a hot block, which may
    /// compress the least recently used hot block to stay within the hot budget.
    pub fn push_back(&mut self, data: u8) {
        self.write_block.push(data);
        if self.write_block.len() == BLOCK_SIZE_BYTES {
            self.seal_write_block();
        }
    }

    /// Returns the byte at `index`, or `None` if `index >= self.len()`.
    ///
    /// Takes `&mut self` as reading a cold block decompresses it, which may compress the least
    /// recently used hot block to stay within the hot budget.
    pub fn try_get(&mut self, index: usize) -> Option<u8> {
        let block_id = index / BLOCK_SIZE_BYTES;
        let offset = index % BLOCK_SIZE_BYTES;
        if block_id == self.blocks.len() {
            return self.write_block.get(offset).copied();
        }
        match self.blocks.get(block_id)? {
            Block::Hot { .. } => self.mark_recently_used(block_id),
            Block::Cold { .. } => self.promote_to_hot(block_id),
        }
        Some(self.get_hot_block_bytes(block_id)[offset])
    }

    /// Returns the byte at `index`, see [`Self::try_get`].
    ///
    /// Panics if `index >= self.len()`.
    pub fn get(&mut self, index: usize) -> u8 {
        self.try_get(index).unwrap_or_else(|| {
            panic!(
                "Index {index} out of bounds for DynamicCompressedBuffer of length {}",
                self.len()
            )
        })
    }

    /// Bytes held by the cold blocks in compressed form.
    pub fn get_compressed_size_bytes(&self) -> usize {
        self.blocks
            .iter()
            .map(|block| match block {
                Block::Hot { .. } => 0,
                Block::Cold { compressed } => compressed.len(),
            })
            .sum()
    }

    /// Bytes held uncompressed: the hot blocks plus the block being appended to.
    /// Never more than `(MAX_HOT_BLOCKS + 1) * BLOCK_SIZE_BYTES`.
    pub fn get_uncompressed_size_bytes(&self) -> usize {
        self.hot_lru.len() * BLOCK_SIZE_BYTES + self.write_block.len()
    }

    /// Moves the full write block into `blocks` as the most recently used hot block.
    fn seal_write_block(&mut self) {
        let mut next_write_block = self
            .make_room_for_hot_block()
            .unwrap_or_else(|| Vec::with_capacity(BLOCK_SIZE_BYTES));
        next_write_block.clear();
        let full_block = std::mem::replace(&mut self.write_block, next_write_block);
        self.hot_lru.push_back(self.blocks.len());
        self.blocks.push(Block::Hot { raw: full_block });
    }

    fn mark_recently_used(&mut self, block_id: usize) {
        // Sequential reads hit the same block repeatedly, so skip the scan in that case.
        if self.hot_lru.back() == Some(&block_id) {
            return;
        }
        if let Some(position) = self.hot_lru.iter().position(|&id| id == block_id) {
            self.hot_lru.remove(position);
        }
        self.hot_lru.push_back(block_id);
    }

    /// Decompresses cold block `block_id` and makes it the most recently used hot block.
    fn promote_to_hot(&mut self, block_id: usize) {
        // Making room first lets the evicted block's buffer be reused for this one.
        let mut raw = self.make_room_for_hot_block().unwrap_or_default();
        raw.resize(BLOCK_SIZE_BYTES, 0);

        let block = &mut self.blocks[block_id];
        let Block::Cold { compressed } = block else {
            unreachable!("Block {block_id} promoted to hot while already hot");
        };
        let decompressed_len = lz4_flex::block::decompress_into(compressed, &mut raw)
            .unwrap_or_else(|e| {
                panic!(
                    "Unable to decompress block {block_id} ({} compressed bytes): {e}",
                    compressed.len()
                )
            });
        assert_eq!(
            decompressed_len, BLOCK_SIZE_BYTES,
            "Block {block_id} decompressed to {decompressed_len} bytes, expected {BLOCK_SIZE_BYTES}"
        );
        *block = Block::Hot { raw };
        self.hot_lru.push_back(block_id);
    }

    /// Makes the least recently used hot block cold if the hot budget is full, returning its
    /// uncompressed buffer for reuse. Returns `None` when there is still room.
    fn make_room_for_hot_block(&mut self) -> Option<Vec<u8>> {
        if self.hot_lru.len() < MAX_HOT_BLOCKS {
            return None;
        }
        let block_id = self.hot_lru.pop_front()?;
        let block = &mut self.blocks[block_id];
        let Block::Hot { raw } = block else {
            unreachable!("Block {block_id} in the hot LRU is cold");
        };
        let raw = std::mem::take(raw);
        *block = Block::Cold {
            compressed: compress_block(&raw),
        };
        Some(raw)
    }

    fn get_hot_block_bytes(&self, block_id: usize) -> &[u8] {
        match &self.blocks[block_id] {
            Block::Hot { raw } => raw,
            Block::Cold { .. } => unreachable!("Block {block_id} read while cold"),
        }
    }
}

fn compress_block(raw: &[u8]) -> Vec<u8> {
    let mut compressed = lz4_flex::block::compress(raw);
    // `compress` allocates for the worst case output size; release the unused capacity so cold
    // blocks actually save memory.
    compressed.shrink_to_fit();
    compressed
}

impl Extend<u8> for DynamicCompressedBuffer {
    fn extend<I: IntoIterator<Item = u8>>(&mut self, iter: I) {
        for data in iter {
            self.push_back(data);
        }
    }
}

impl FromIterator<u8> for DynamicCompressedBuffer {
    fn from_iter<I: IntoIterator<Item = u8>>(iter: I) -> Self {
        let mut buffer = Self::default();
        buffer.extend(iter);
        buffer
    }
}

#[cfg(test)]
mod tests {
    //! Every read is checked against the same bytes held in a plain `Vec<u8>`, which serves as the
    //! independent reference. Sizes are written in terms of `BLOCK_SIZE_BYTES` and
    //! `MAX_HOT_BLOCKS` so the tests keep exercising evictions if either constant is tuned.

    use super::*;

    /// Full blocks that fill the hot budget and leave this many blocks cold.
    const COLD_BLOCK_COUNT: usize = 4;
    const FULL_BLOCK_COUNT: usize = MAX_HOT_BLOCKS + COLD_BLOCK_COUNT;

    /// Numerical Recipes 32-bit LCG (a = 1664525, c = 1013904223), deterministic without `rand`.
    struct Lcg {
        state: u32,
    }

    impl Lcg {
        fn next_u32(&mut self) -> u32 {
            self.state = self.state.wrapping_mul(1664525).wrapping_add(1013904223);
            self.state
        }

        /// Uses the high bits, as the low bits of an LCG have short periods.
        fn next_below(&mut self, bound: usize) -> usize {
            (self.next_u32() >> 8) as usize % bound
        }
    }

    /// Grid-like text: a repeating row pattern broken into lines of a different period.
    fn create_patterned_text(len: usize) -> Vec<u8> {
        const ROW_PATTERN: &[u8] = b"#..#.##...#";
        const LINE_LENGTH: usize = 37;
        (0..len)
            .map(|i| {
                if i % LINE_LENGTH == LINE_LENGTH - 1 {
                    b'\n'
                } else {
                    ROW_PATTERN[i % ROW_PATTERN.len()]
                }
            })
            .collect()
    }

    fn create_random_bytes(len: usize, seed: u32) -> Vec<u8> {
        let mut lcg = Lcg { state: seed };
        (0..len).map(|_| (lcg.next_u32() >> 24) as u8).collect()
    }

    fn is_hot(buffer: &DynamicCompressedBuffer, block_id: usize) -> bool {
        matches!(buffer.blocks[block_id], Block::Hot { .. })
    }

    fn assert_within_hot_budget(buffer: &DynamicCompressedBuffer) {
        let hot_block_count = (0..buffer.blocks.len())
            .filter(|&id| is_hot(buffer, id))
            .count();
        assert_eq!(hot_block_count, buffer.hot_lru.len());
        assert!(buffer.hot_lru.len() <= MAX_HOT_BLOCKS);
        assert!(buffer.hot_lru.iter().all(|&id| is_hot(buffer, id)));
        assert!(buffer.get_uncompressed_size_bytes() <= (MAX_HOT_BLOCKS + 1) * BLOCK_SIZE_BYTES);
    }

    #[test]
    fn test_empty_buffer_has_no_bytes() {
        let mut buffer = DynamicCompressedBuffer::default();
        assert_eq!(buffer.len(), 0);
        assert!(buffer.is_empty());
        assert_eq!(buffer.try_get(0), None);
        assert_eq!(buffer.get_compressed_size_bytes(), 0);
        assert_eq!(buffer.get_uncompressed_size_bytes(), 0);
    }

    #[test]
    fn test_filling_past_hot_budget_compresses_oldest_blocks() {
        let reference = create_patterned_text(FULL_BLOCK_COUNT * BLOCK_SIZE_BYTES);
        let buffer: DynamicCompressedBuffer = reference.iter().copied().collect();

        assert_eq!(buffer.blocks.len(), FULL_BLOCK_COUNT);
        assert!((0..COLD_BLOCK_COUNT).all(|id| !is_hot(&buffer, id)));
        assert!((COLD_BLOCK_COUNT..FULL_BLOCK_COUNT).all(|id| is_hot(&buffer, id)));
        assert_within_hot_budget(&buffer);
    }

    #[test]
    fn test_reads_every_byte_forwards_and_backwards() {
        let reference = create_patterned_text(FULL_BLOCK_COUNT * BLOCK_SIZE_BYTES + 10);
        let mut buffer: DynamicCompressedBuffer = reference.iter().copied().collect();

        assert_eq!(buffer.len(), reference.len());
        assert!(!buffer.is_empty());
        for index in (0..reference.len()).chain((0..reference.len()).rev()) {
            assert_eq!(buffer.get(index), reference[index], "index {index}");
        }
        assert_within_hot_budget(&buffer);
        assert_eq!(buffer.try_get(reference.len()), None);
        assert_eq!(buffer.try_get(usize::MAX), None);
    }

    #[test]
    fn test_exactly_full_blocks_leave_empty_write_block() {
        let reference = create_patterned_text(2 * BLOCK_SIZE_BYTES);
        let mut buffer: DynamicCompressedBuffer = reference.iter().copied().collect();

        assert_eq!(buffer.blocks.len(), 2);
        assert!(buffer.write_block.is_empty());
        assert_eq!(buffer.len(), reference.len());
        assert_eq!(buffer.get(0), reference[0]);
        assert_eq!(
            buffer.get(reference.len() - 1),
            reference[reference.len() - 1]
        );
        assert_eq!(buffer.try_get(reference.len()), None);

        buffer.push_back(b'x');
        assert_eq!(buffer.get(reference.len()), b'x');
        assert_eq!(buffer.try_get(reference.len() + 1), None);
    }

    #[test]
    #[should_panic(expected = "Index 3 out of bounds for DynamicCompressedBuffer of length 3")]
    fn test_get_out_of_bounds_panics() {
        let mut buffer: DynamicCompressedBuffer = b"abc".iter().copied().collect();
        buffer.get(3);
    }

    #[test]
    fn test_matches_reference_with_sliding_reader_and_appender() {
        let source = create_patterned_text(4 * MAX_HOT_BLOCKS * BLOCK_SIZE_BYTES);
        let mut reference = Vec::new();
        let mut buffer = DynamicCompressedBuffer::default();
        let mut lcg = Lcg { state: 0xC0FFEE };
        let mut reader_position = 0;

        // Appends 1.5 bytes per step on average while the reader advances 1, so the reader falls
        // behind into compressed blocks while the tail stays hot.
        while reference.len() < source.len() {
            for _ in 0..lcg.next_below(4) {
                let data = source[reference.len()];
                reference.push(data);
                buffer.push_back(data);
            }
            if reader_position < reference.len() {
                assert_eq!(buffer.get(reader_position), reference[reader_position]);
                reader_position += 1;
            }
            if !reference.is_empty() {
                let near_tail = reference.len() - 1 - lcg.next_below(reference.len().min(20));
                assert_eq!(buffer.get(near_tail), reference[near_tail]);
                if lcg.next_below(16) == 0 {
                    let anywhere = lcg.next_below(reference.len());
                    assert_eq!(buffer.get(anywhere), reference[anywhere]);
                }
            }
            assert_eq!(buffer.len(), reference.len());
            if lcg.next_below(64) == 0 {
                assert_within_hot_budget(&buffer);
            }
        }
        assert_within_hot_budget(&buffer);
    }

    #[test]
    fn test_alternating_reads_across_cold_boundary_make_both_blocks_hot() {
        let reference = create_patterned_text(FULL_BLOCK_COUNT * BLOCK_SIZE_BYTES);
        let mut buffer: DynamicCompressedBuffer = reference.iter().copied().collect();
        assert!(!is_hot(&buffer, 1));
        assert!(!is_hot(&buffer, 2));

        for _ in 0..100 {
            for index in [2 * BLOCK_SIZE_BYTES - 1, 2 * BLOCK_SIZE_BYTES] {
                assert_eq!(buffer.get(index), reference[index]);
            }
        }
        assert!(is_hot(&buffer, 1));
        assert!(is_hot(&buffer, 2));
        assert_within_hot_budget(&buffer);
    }

    #[test]
    fn test_recently_used_block_survives_eviction() {
        let reference = create_patterned_text(FULL_BLOCK_COUNT * BLOCK_SIZE_BYTES);
        let mut buffer: DynamicCompressedBuffer = reference.iter().copied().collect();
        let oldest_hot = COLD_BLOCK_COUNT;
        let second_oldest_hot = COLD_BLOCK_COUNT + 1;

        buffer.get(oldest_hot * BLOCK_SIZE_BYTES);
        // `second_oldest_hot` is now least recently used, so promoting block 0 must evict it.
        buffer.get(0);
        assert!(is_hot(&buffer, 0));
        assert!(is_hot(&buffer, oldest_hot));
        assert!(!is_hot(&buffer, second_oldest_hot));
        assert_within_hot_budget(&buffer);

        // Evicted blocks are compressed again and must still read back correctly.
        let index = second_oldest_hot * BLOCK_SIZE_BYTES + 5;
        assert_eq!(buffer.get(index), reference[index]);
    }

    #[test]
    fn test_incompressible_data_round_trips() {
        let reference = create_random_bytes(FULL_BLOCK_COUNT * BLOCK_SIZE_BYTES + 10, 7);
        let mut buffer: DynamicCompressedBuffer = reference.iter().copied().collect();

        for index in (0..reference.len()).chain((0..reference.len()).rev()) {
            assert_eq!(buffer.get(index), reference[index], "index {index}");
        }
        assert_within_hot_budget(&buffer);
    }

    #[test]
    fn test_patterned_text_is_compressed() {
        let reference = create_patterned_text(1024 * 1024);
        let mut buffer: DynamicCompressedBuffer = reference.iter().copied().collect();

        assert_eq!(buffer.len(), reference.len());
        assert!(
            buffer.get_compressed_size_bytes() < reference.len() / 10,
            "{} compressed bytes for {} bytes of patterned text",
            buffer.get_compressed_size_bytes(),
            reference.len()
        );
        assert_within_hot_budget(&buffer);

        let mut lcg = Lcg { state: 42 };
        for _ in 0..1000 {
            let index = lcg.next_below(reference.len());
            assert_eq!(buffer.get(index), reference[index], "index {index}");
        }
        assert_within_hot_budget(&buffer);
    }
}
