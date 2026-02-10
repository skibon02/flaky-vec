/// A chunked vector that keeps elements in 2D layers for efficient insertions/deletions.
///
/// Unlike Vec, most operations happen locally within a chunk, avoiding massive
/// memory shifts. Chunks split when full, merge when underpopulated.
///
/// Chunk size is configurable via const generic (default 64).
#[derive(Clone)]
pub struct FlakyVec<T, const CHUNK: usize = 64> {
    chunks: Vec<Vec<T>>,
    /// Prefix-sum offsets: offsets[i] = start index of chunk i.
    /// Enables O(log chunks) lookups via `partition_point`.
    offsets: Vec<usize>,
    len: usize,
}

impl<T, const CHUNK: usize> FlakyVec<T, CHUNK> {
    const MIN_CHUNK: usize = CHUNK / 2;

    pub fn new() -> Self {
        const { assert!(CHUNK >= 2, "chunk size must be at least 2"); }
        Self {
            chunks: vec![Vec::with_capacity(CHUNK)],
            offsets: vec![0],
            len: 0,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        const { assert!(CHUNK >= 2, "chunk size must be at least 2"); }
        let chunk_count = (capacity / CHUNK).max(1);
        let mut chunks = Vec::with_capacity(chunk_count);
        for _ in 0..chunk_count {
            chunks.push(Vec::with_capacity(CHUNK));
        }
        Self {
            chunks,
            offsets: vec![0; chunk_count],
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn capacity(&self) -> usize {
        self.chunks.iter().map(|c| c.capacity()).sum()
    }

    pub fn push(&mut self, value: T) {
        if let Some(last_chunk) = self.chunks.last_mut() {
            if last_chunk.len() < CHUNK {
                last_chunk.push(value);
                self.len += 1;
                return;
            }
        }

        let mut new_chunk = Vec::with_capacity(CHUNK);
        new_chunk.push(value);
        self.offsets.push(self.len);
        self.chunks.push(new_chunk);
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        while let Some(last_chunk) = self.chunks.last_mut() {
            if let Some(value) = last_chunk.pop() {
                self.len -= 1;

                if last_chunk.is_empty() && self.chunks.len() > 1 {
                    self.chunks.pop();
                    self.offsets.pop();
                }

                return Some(value);
            } else if self.chunks.len() > 1 {
                self.chunks.pop();
                self.offsets.pop();
            } else {
                break;
            }
        }
        None
    }

    fn locate_chunk(&self, index: usize) -> (usize, usize) {
        let chunk_idx = self.offsets.partition_point(|&o| o <= index) - 1;
        (chunk_idx, index - self.offsets[chunk_idx])
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            return None;
        }
        let (ci, li) = self.locate_chunk(index);
        Some(&self.chunks[ci][li])
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            return None;
        }
        let (ci, li) = self.locate_chunk(index);
        Some(&mut self.chunks[ci][li])
    }

    pub fn insert(&mut self, index: usize, value: T) {
        assert!(index <= self.len, "index out of bounds");

        let (chunk_idx, local_idx) = if self.len == 0 {
            (0, 0)
        } else if index == self.len {
            let last = self.chunks.len() - 1;
            (last, index - self.offsets[last])
        } else {
            self.locate_chunk(index)
        };

        self.chunks[chunk_idx].insert(local_idx, value);
        self.len += 1;

        for o in &mut self.offsets[chunk_idx + 1..] {
            *o += 1;
        }

        if self.chunks[chunk_idx].len() > CHUNK {
            self.split_chunk(chunk_idx);
        }
    }

    pub fn remove(&mut self, index: usize) -> T {
        assert!(index < self.len, "index out of bounds");

        let (chunk_idx, local_idx) = self.locate_chunk(index);
        let value = self.chunks[chunk_idx].remove(local_idx);
        self.len -= 1;

        for o in &mut self.offsets[chunk_idx + 1..] {
            *o -= 1;
        }

        if self.chunks[chunk_idx].len() < Self::MIN_CHUNK && self.chunks.len() > 1 {
            self.merge_chunks(chunk_idx);
        }

        value
    }

    fn split_chunk(&mut self, chunk_idx: usize) {
        let split_point = CHUNK / 2;
        let right_half = self.chunks[chunk_idx].split_off(split_point);
        self.chunks.insert(chunk_idx + 1, right_half);
        self.offsets.insert(chunk_idx + 1, self.offsets[chunk_idx] + split_point);
    }

    fn merge_chunks(&mut self, chunk_idx: usize) {
        if chunk_idx + 1 < self.chunks.len() {
            let next_chunk = self.chunks.remove(chunk_idx + 1);
            self.offsets.remove(chunk_idx + 1);
            self.chunks[chunk_idx].extend(next_chunk);
            if self.chunks[chunk_idx].len() > CHUNK {
                self.split_chunk(chunk_idx);
            }
        } else if chunk_idx > 0 && self.chunks[chunk_idx].is_empty() {
            self.chunks.remove(chunk_idx);
            self.offsets.remove(chunk_idx);
        } else if chunk_idx > 0 {
            let current_chunk = self.chunks.remove(chunk_idx);
            self.offsets.remove(chunk_idx);
            self.chunks[chunk_idx - 1].extend(current_chunk);
            if self.chunks[chunk_idx - 1].len() > CHUNK {
                self.split_chunk(chunk_idx - 1);
            }
        }
    }

    pub fn clear(&mut self) {
        self.chunks.clear();
        self.chunks.push(Vec::with_capacity(CHUNK));
        self.offsets.clear();
        self.offsets.push(0);
        self.len = 0;
    }

    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            chunks: &self.chunks,
            chunk_idx: 0,
            item_idx: 0,
            remaining: self.len,
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        let remaining = self.len;
        IterMut {
            chunks: &mut self.chunks,
            chunk_idx: 0,
            item_idx: 0,
            remaining,
        }
    }
}

impl<T, const CHUNK: usize> Default for FlakyVec<T, CHUNK> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const CHUNK: usize> std::ops::Index<usize> for FlakyVec<T, CHUNK> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index).expect("index out of bounds")
    }
}

impl<T, const CHUNK: usize> std::ops::IndexMut<usize> for FlakyVec<T, CHUNK> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.get_mut(index).expect("index out of bounds")
    }
}

// ==================== Iterators ====================

pub struct Iter<'a, T> {
    chunks: &'a [Vec<T>],
    chunk_idx: usize,
    item_idx: usize,
    remaining: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        while self.chunk_idx < self.chunks.len() {
            let chunk = &self.chunks[self.chunk_idx];
            if self.item_idx < chunk.len() {
                let item = &chunk[self.item_idx];
                self.item_idx += 1;
                self.remaining -= 1;
                return Some(item);
            }
            self.chunk_idx += 1;
            self.item_idx = 0;
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}

pub struct IterMut<'a, T> {
    chunks: &'a mut [Vec<T>],
    chunk_idx: usize,
    item_idx: usize,
    remaining: usize,
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        while self.chunk_idx < self.chunks.len() {
            if self.item_idx < self.chunks[self.chunk_idx].len() {
                let item_idx = self.item_idx;
                self.item_idx += 1;
                self.remaining -= 1;

                // SAFETY: each element is yielded exactly once with non-overlapping lifetime
                let ptr = &mut self.chunks[self.chunk_idx][item_idx] as *mut T;
                return Some(unsafe { &mut *ptr });
            }
            self.chunk_idx += 1;
            self.item_idx = 0;
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for IterMut<'_, T> {}

pub struct IntoIter<T> {
    chunks: std::vec::IntoIter<Vec<T>>,
    current: std::vec::IntoIter<T>,
    remaining: usize,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(item) = self.current.next() {
                self.remaining -= 1;
                return Some(item);
            }
            self.current = self.chunks.next()?.into_iter();
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}

impl<T, const CHUNK: usize> IntoIterator for FlakyVec<T, CHUNK> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        let remaining = self.len;
        let mut chunks = self.chunks.into_iter();
        let current = chunks
            .next()
            .map(IntoIterator::into_iter)
            .unwrap_or_else(|| Vec::new().into_iter());
        IntoIter { chunks, current, remaining }
    }
}

impl<'a, T, const CHUNK: usize> IntoIterator for &'a FlakyVec<T, CHUNK> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, T, const CHUNK: usize> IntoIterator for &'a mut FlakyVec<T, CHUNK> {
    type Item = &'a mut T;
    type IntoIter = IterMut<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

// ==================== FromIterator / Extend ====================

impl<T, const CHUNK: usize> FromIterator<T> for FlakyVec<T, CHUNK> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut vec = Self::new();
        vec.extend(iter);
        vec
    }
}

impl<T, const CHUNK: usize> Extend<T> for FlakyVec<T, CHUNK> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        let mut iter = iter.into_iter();

        // Fill the last chunk to capacity first
        if let Some(last) = self.chunks.last_mut() {
            while last.len() < CHUNK {
                match iter.next() {
                    Some(item) => {
                        last.push(item);
                        self.len += 1;
                    }
                    None => return,
                }
            }
        }

        // Bulk-fill new chunks without per-element branch overhead
        loop {
            let mut chunk = Vec::with_capacity(CHUNK);
            while chunk.len() < CHUNK {
                match iter.next() {
                    Some(item) => chunk.push(item),
                    None => {
                        if !chunk.is_empty() {
                            self.offsets.push(self.len);
                            self.len += chunk.len();
                            self.chunks.push(chunk);
                        }
                        return;
                    }
                }
            }
            self.offsets.push(self.len);
            self.len += CHUNK;
            self.chunks.push(chunk);
        }
    }
}

// ==================== Debug / invariants ====================

#[cfg(any(test, fuzzing))]
impl<T, const CHUNK: usize> FlakyVec<T, CHUNK> {
    pub fn check_invariants(&self) {
        let actual_len: usize = self.chunks.iter().map(|c| c.len()).sum();
        assert_eq!(actual_len, self.len, "len mismatch: chunks hold {actual_len}, self.len = {}", self.len);

        assert!(!self.chunks.is_empty(), "chunks must never be empty");

        for (i, chunk) in self.chunks.iter().enumerate() {
            assert!(
                chunk.len() <= CHUNK,
                "chunk {i} has {} elements, exceeds CHUNK ({CHUNK})",
                chunk.len()
            );
        }

        if self.chunks.len() > 1 {
            for (i, chunk) in self.chunks.iter().enumerate() {
                assert!(!chunk.is_empty(), "chunk {i} is empty but there are {} chunks", self.chunks.len());
            }
        }

        assert_eq!(self.offsets.len(), self.chunks.len(), "offsets/chunks length mismatch");
        let mut expected_offset = 0;
        for (i, chunk) in self.chunks.iter().enumerate() {
            assert_eq!(self.offsets[i], expected_offset, "offset mismatch at chunk {i}: cached {}, expected {}", self.offsets[i], expected_offset);
            expected_offset += chunk.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_push_pop() {
        let mut vec: FlakyVec<_> = FlakyVec::new();
        vec.push(1);
        vec.push(2);
        vec.push(3);

        assert_eq!(vec.len(), 3);
        assert_eq!(vec.pop(), Some(3));
        assert_eq!(vec.pop(), Some(2));
        assert_eq!(vec.len(), 1);
    }

    #[test]
    fn indexing() {
        let mut vec: FlakyVec<_> = FlakyVec::new();
        for i in 0..100 {
            vec.push(i);
        }

        assert_eq!(vec[0], 0);
        assert_eq!(vec[50], 50);
        assert_eq!(vec[99], 99);
    }

    #[test]
    fn insert_and_remove() {
        let mut vec: FlakyVec<_> = FlakyVec::new();
        for i in 0..10 {
            vec.push(i);
        }

        vec.insert(5, 999);
        assert_eq!(vec[5], 999);
        assert_eq!(vec.len(), 11);

        let removed = vec.remove(5);
        assert_eq!(removed, 999);
        assert_eq!(vec[5], 5);
    }

    #[test]
    fn chunk_splitting() {
        let mut vec: FlakyVec<_> = FlakyVec::new();
        for i in 0..200 {
            vec.push(i);
        }

        assert!(vec.chunks.len() > 1);

        for i in 0..200 {
            assert_eq!(vec[i], i);
        }
    }

    #[test]
    fn iteration() {
        let mut vec: FlakyVec<_> = FlakyVec::new();
        for i in 0..50 {
            vec.push(i);
        }

        let collected: Vec<_> = vec.iter().copied().collect();
        assert_eq!(collected, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn from_iterator() {
        let vec: FlakyVec<_> = (0..100).collect();
        assert_eq!(vec.len(), 100);
        assert_eq!(vec[0], 0);
        assert_eq!(vec[99], 99);
        vec.check_invariants();
    }

    #[test]
    fn into_iter() {
        let vec: FlakyVec<_> = (0..100).collect();
        let collected: Vec<_> = vec.into_iter().collect();
        assert_eq!(collected, (0..100).collect::<Vec<_>>());
    }

    #[test]
    fn into_iter_empty() {
        let vec: FlakyVec<i32> = FlakyVec::new();
        let collected: Vec<_> = vec.into_iter().collect();
        assert!(collected.is_empty());
    }

    #[test]
    fn for_loop_ref() {
        let vec: FlakyVec<_> = (0..10).collect();
        let mut sum = 0;
        for &x in &vec {
            sum += x;
        }
        assert_eq!(sum, 45);
    }

    #[test]
    fn custom_chunk_size() {
        let mut vec: FlakyVec<i32, 8> = FlakyVec::new();
        for i in 0..100 {
            vec.push(i);
        }
        assert_eq!(vec.len(), 100);
        assert_eq!(vec[0], 0);
        assert_eq!(vec[99], 99);
        vec.check_invariants();
    }

    #[test]
    fn bulk_extend() {
        let mut vec: FlakyVec<_> = (0..50).collect();
        vec.extend(50..200);
        assert_eq!(vec.len(), 200);
        for i in 0..200 {
            assert_eq!(vec[i], i);
        }
        vec.check_invariants();
    }

    #[test]
    fn exact_size_iterator() {
        let vec: FlakyVec<_> = (0..100).collect();
        let iter = vec.iter();
        assert_eq!(iter.len(), 100);

        let into_iter = vec.into_iter();
        assert_eq!(into_iter.len(), 100);
    }
}
