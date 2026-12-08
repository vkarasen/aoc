# Day 8 — 2026

## Problem

A seed word is extended forever: step `n` appends a reversed copy of the `n`
letters starting at position `n`. Given a seed, a start position and a length,
read out the password window. Part B asks the same question with the window
shifted forward by 10^14, where the extended string holds on the order of
10^14 characters and can never be built.

## Technique

Positional unwinding. The extended string is never materialised; instead a
single position `k` is resolved on demand. With `L(n) = l0 + n(n+1)/2`, step
`n` occupies `L(n-1)+1 ..= L(n)`. Finding that batch from `k - l0` (integer
square root of `8m+1` on a `u128`, so the triangular index cannot overflow)
gives the offset `x_n` inside the batch, which inverts the reverse-and-append
map to `x_prev = 2n - x_n`. Since `x_prev < k` the walk strictly decreases and
lands in the seed within `O(log log k)` steps — the whole password costs
`len * O(log log k)`.

## Shape

`run-longer`: part A and part B are the same point query over the same model;
part B is `password(self.start + PART_B_OFFSET)`. Only the start offset differs,
so part A's answer is untouched.

## Crates

`winnow` for parsing (`dec_uint`, `take_while`, `preceded`/`terminated`);
`std` only otherwise — `u128::isqrt` does the overflow-free triangular lookup.
No algorithm crate is needed because the structure is never built.

## Similar-to

None in-repo yet — this is the first self-similar / point-query day, so there
is no prior day to reuse a shape from.
