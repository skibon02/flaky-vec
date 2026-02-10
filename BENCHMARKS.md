# FlakyVec vs Vec — Benchmark Results

Collected on Linux 6.14, Rust 1.93.0, `cargo bench` (criterion 0.5, release profile).
Element types: `u8` (1B), `u64` (8B), `[u8; 256]` (256B).

Two FlakyVec columns where shown: **initial** (no cache, chunk size 32, linear
chunk scan) and **current** (prefix-sum offsets with `partition_point` binary
search, chunk size 64).

> Initial and current numbers come from separate benchmark sessions.
> Vec numbers serve as a cross-session sanity check — consistent within ~10%.

## Raw Results

### Iteration (iterator-based, u8)

Fewer chunks (64 vs 32 elements each) → fewer pointer hops → measurable improvement.

| Size  | FlakyVec (initial) | FlakyVec (current) | Vec      | Speedup | Ratio (curr/Vec) |
|-------|--------------------|--------------------|----------|---------|------------------|
| 100   | 48.7 ns            | 41.3 ns            | 11.9 ns  | 1.2x    | 3.5x slower      |
| 1,000 | 430 ns             | 421 ns             | 122 ns   | ~1x     | 3.5x slower      |
| 10,000| 4.80 µs            | 4.15 µs            | 1.25 µs  | 1.2x    | 3.3x slower      |

### Iteration (index-based, u8)

The big win: binary search on prefix-sum offsets replaces O(chunks) linear scan
per access. Combined with half as many chunks, O(n log n) total vs O(n²/32).

| Size  | FlakyVec (initial) | FlakyVec (current) | Vec      | Speedup  | Ratio (curr/Vec) |
|-------|--------------------|--------------------|----------|----------|------------------|
| 100   | 117 ns             | 189 ns             | 11.8 ns  | 0.6x     | 16x slower       |
| 1,000 | 7.32 µs            | 3.97 µs            | 124 ns   | **1.8x** | 32x slower       |
| 10,000| 505 µs             | 78.1 µs            | 1.29 µs  | **6.5x** | 61x slower       |

### Iteration by element size (iterator-based, 10k elements)

| Elem size | FlakyVec  | Vec       | Ratio            |
|-----------|-----------|-----------|------------------|
| u8 (1B)   | 4.15 µs   | 1.25 µs   | 3.3x slower      |
| u64 (8B)  | 5.70 µs   | 891 ns    | 6.4x slower      |
| 256B      | 8.17 µs   | 20.6 µs   | **2.5x faster**  |

### insert(0) — u8

| Size  | FlakyVec (initial) | FlakyVec (current) | Vec      | Speedup  | Ratio (curr/Vec) |
|-------|--------------------|--------------------|----------|----------|------------------|
| 100   | 130 ns             | 83.2 ns            | 47.0 ns  | **1.6x** | 1.8x slower      |
| 1,000 | 275 ns             | 193 ns             | 169 ns   | **1.4x** | 1.1x slower      |
| 10,000| 2.13 µs            | 528 ns             | 1.06 µs  | **4.0x** | **2.0x faster**  |

### insert(0) — by element size, 10k elements

| Elem size | FlakyVec (initial) | FlakyVec (current) | Vec       | Ratio (curr/Vec)  |
|-----------|--------------------|--------------------|-----------|-------------------|
| u8 (1B)   | 2.13 µs            | 528 ns             | 1.06 µs   | **2.0x faster**   |
| u64 (8B)  | 706 ns             | 847 ns             | 7.93 µs   | **9.4x faster**   |
| 256B      | 4.75 µs            | 4.57 µs            | 657 µs    | **144x faster**   |

### insert(len/2) — u8

| Size  | FlakyVec (initial) | FlakyVec (current) | Vec      | Speedup  | Ratio (curr/Vec) |
|-------|--------------------|--------------------|----------|----------|------------------|
| 100   | 170 ns             | 83.5 ns            | 47.3 ns  | **2.0x** | 1.8x slower      |
| 1,000 | 375 ns             | 199 ns             | 159 ns   | **1.9x** | 1.3x slower      |
| 10,000| 516 ns             | 370 ns             | 1.01 µs  | **1.4x** | **2.7x faster**  |

### remove(0) — u8

The known tradeoff: offset update shifts all offsets[1..] — O(chunks) cost.
With chunk size 64, there are ~half as many chunks as before, softening the blow.

| Size  | FlakyVec (initial) | FlakyVec (current) | Vec      | Speedup | Ratio (curr/Vec) |
|-------|--------------------|--------------------|----------|---------|------------------|
| 100   | 18.5 ns            | 22.8 ns            | 10.3 ns  | 0.8x    | 2.2x slower      |
| 1,000 | 25.1 ns            | 49.9 ns            | 66.0 ns  | 0.5x    | **1.3x faster**  |
| 10,000| 34.1 ns            | 173 ns             | 670 ns   | 0.2x    | **3.9x faster**  |

### remove(len/2) — u8

Binary search finds the middle chunk in O(log chunks); offset update only
touches the second half of the array.

| Size  | FlakyVec (initial) | FlakyVec (current) | Vec      | Speedup  | Ratio (curr/Vec) |
|-------|--------------------|--------------------|----------|----------|------------------|
| 100   | 17.1 ns            | 21.0 ns            | 9.9 ns   | 0.8x    | 2.1x slower       |
| 1,000 | 68.3 ns            | 44.6 ns            | 48.4 ns  | **1.5x**| **1.1x faster**   |
| 10,000| 577 ns             | 146 ns             | 394 ns   | **4.0x**| **2.7x faster**   |

### push(val) — u8

Not affected by offset cache (always appends to last chunk). Chunk size 64
means fewer chunk allocations overall.

| Size  | FlakyVec  | Vec      | Ratio       |
|-------|-----------|----------|-------------|
| 100   | 17.5 ns   | 49.8 ns  | 2.8x faster |
| 1,000 | 21.0 ns   | 137 ns   | 6.5x faster |
| 10,000| 26.6 ns   | 940 ns   | 35x faster  |

⚠️ **push caveat**: `iter_batched` clones per iteration. `Vec::clone` yields
capacity=len, so every push triggers full reallocation. FlakyVec only reallocs
one 64-element chunk. These numbers reflect "push after clone", not steady-state.

---

## Analysis

### 1. Offsets + larger chunks: compound improvement

Two changes stacked:

- **Prefix-sum offsets** with binary search: O(log chunks) lookup vs O(chunks)
- **Chunk size 32 → 64**: half the chunks, fewer hops during iteration, smaller
  offset arrays to update

The combination is multiplicative for index-based access:
`iteration_linear/10000`: 505µs → 78.1µs (**6.5x**). Half the chunks × log
instead of linear = dramatic improvement.

### 2. Iteration: closing the gap

Larger chunks mean fewer pointer hops. Iterator-based iteration improved from
~4.3x slower to ~3.3x slower at 10k — meaningful but Vec still dominates for
small elements due to contiguous prefetching.

**256B elements**: FlakyVec's 16KB chunks (64 × 256B) still fit well in L1 cache,
maintaining the **2.5x advantage** over Vec at 10k.

### 3. Insert/remove: wins across the board

| Operation at 10k   | Initial  | Current  | Vec      | Speedup | vs Vec         |
|---------------------|----------|----------|----------|---------|----------------|
| insert(0) u8        | 2.13 µs  | 528 ns   | 1.06 µs  | 4.0x    | **2.0x faster**|
| insert(len/2) u8    | 516 ns   | 370 ns   | 1.01 µs  | 1.4x    | **2.7x faster**|
| remove(len/2) u8    | 577 ns   | 146 ns   | 394 ns   | 4.0x    | **2.7x faster**|
| insert(0) u64       | 706 ns   | 847 ns   | 7.93 µs  | —       | **9.4x faster**|
| insert(0) 256B      | 4.75 µs  | 4.57 µs  | 657 µs   | ~1x     | **144x faster**|

FlakyVec now beats Vec on every mutation benchmark at 10k elements, even for u8.

### 4. remove(0): the tradeoff price

The offset update (shifting all offsets[1..]) still costs O(chunks), but with
64-element chunks there are ~156 chunks at 10k instead of ~313. The regression
from initial is 34ns → 173ns — still **3.9x faster than Vec** (670ns).

Compared to the previous chunk-32 offset cache (331ns at 10k), chunk-64 cut
the offset update cost roughly in half.

### 5. Push: even better reallocation story

Chunk size 64 means fewer chunk boundaries hit during sequential push. Combined
with the clone-per-iteration caveat, FlakyVec is 35x faster than Vec at 10k.

---

## When to use FlakyVec

| Workload pattern | Recommendation |
|---|---|
| Iteration-heavy, small elements | **Vec** — 3.3x faster |
| Iteration-heavy, large elements (>64B) | **FlakyVec** — L1 cache wins at scale |
| Frequent insert/remove, any element size | **FlakyVec** — 2-144x faster at 10k |
| Frequent insert/remove, u8, N < ~1k | **Vec** — FlakyVec's constant factors lose |
| Frequent remove(0) | **FlakyVec** — 3.9x faster at 10k (was 17x with sizes cache, offset update cost) |
| Random access by index | **Vec** — O(1) vs O(log chunks), 61x gap at 10k |
| Clone-then-mutate patterns | **FlakyVec** — granular reallocation, 35x at 10k |
| Mixed read + write | **FlakyVec at scale** — mutations dominate the cost budget at N > ~5k |

### The crossover rule of thumb

`N × sizeof(T)` determines FlakyVec's mutation advantage — that's the bytes Vec
must memmove. For 256B elements, FlakyVec dominates at any size. For u8, the
crossover moved down to ~1-5k elements thanks to binary search + larger chunks.
