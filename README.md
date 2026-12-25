# 10^80

> *It is the estimated number of atoms in the observable universe.
> Eternal, unique, and timeless, they form the very essence of who we are.
> In our fleeting human bodies, we rust and fade, yet within us lies the power
> to name each one — a cosmic registry of whispers and syllables that will echo
> long after our species has vanished.*

---

This program names atoms.

Not some of them. **All of them.** Each of the 10^80 abstract atom indices
receives a deterministic, pronounceable, unique name — a whisper assigned by
mathematics.

The number is an estimate, and the index is a formal identifier in the artwork,
not a physical measurement or an identification of an observed atom.

## The naming language (v1)

There are exactly 100 syllables: each of the 20 onsets is paired with
one of five vowels.

- Onsets, in canonical order: b, d, f, g, k, l, m, n, p, r, s, t, v, z, sh, ch, zh, th, br, tr.
- Vowels, in canonical order: a, e, i, o, u.

The intended pronunciations distinguish all sounds (for example, g is always
hard, sh is /ʃ/, ch is /tʃ/, zh is /ʒ/, and th is /θ/).
A canonical name contains exactly 40 hyphen-separated syllables.

`100^40 = 10^80`

This makes the name space exactly equal to the index space. Different spellings
in the fixed alphabet are distinct; actual speech and accents are not required
to preserve every phonemic distinction.

## How it works

1. An unsigned decimal index in `[0, 10^80)` is left-padded to 80 decimal digits.
2. Each pair of digits becomes one base-100 digit. None of the input is discarded.
3. An eight-round Feistel permutation mixes two blocks of 20 digits. Its round
   function uses fixed, portable integer arithmetic to give the names an
   apparently chaotic texture; this is not intended as cryptography.
4. Each permuted digit maps to its unique syllable. The name is returned with
   explicit hyphen boundaries.

### Why there cannot be collisions

Every operation is reversible. Decimal pairing is bijective, and every Feistel
round maps a pair of blocks as follows (addition/subtraction componentwise modulo 100):

```text
forward: (L, R)   -> (R, L + F(R))
inverse: (L', R') -> (R' - F(L'), L')
```

Even a collision in the round function F does not lose information: the other
half is preserved. Because the composition of bijections is itself a bijection,
and the syllable alphabet contains 100 distinct entries, **every one of the
10^80 canonical names corresponds to exactly one index, and vice versa**.
The largest index is 10^80 minus one. Zero is a valid index.

The same index always produces the same name. The same canonical name always
recovers the same index. No randomness. No storage. No floating-point numbers.
No external dependencies. No need to enumerate the universe.

The exact alphabet, mapping and integer constants in version 1.0 are part of
the work; changing them would rename atoms. Golden-vector tests guard the mapping.
The earlier floating-point prototype could not guarantee uniqueness, so names
from it are superseded by v1.

## Example

Atom #42:

```text
shi-ma-bi-bra-fe-the-lo-zo-pi-sa-ru-zu-fe-thi-zhe-le-gi-di-shi-lu-tru-zhi-pi-zu-thi-be-na-chu-sho-le-zi-ga-la-zu-pu-su-gu-tho-no-ko
```

## Run

A standard Rust toolchain is sufficient.

```sh
cargo run -- 42
cargo run -- encode 42
cargo run -- decode "$(cargo run --quiet -- encode 42)"
cargo test
```

The decode command returns `42`. The library also exposes `name_atom` and
`atom_index` for future visual or artistic interfaces.

## Why

Because 10^80 things exist without names, and naming is the oldest human act.
Because code can be a poem, and a poem can be an algorithm.
Because after we rust and fade, the names remain — deterministic,
recoverable, waiting for anyone who knows the index.

---

*Written in Rust. Naturally.*
