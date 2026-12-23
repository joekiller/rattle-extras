# rattle-extras

General-purpose crates for [Rattle](https://github.com/anthropics/rattle), split out of a port of some Team Fortress 2 crates.

| Crate | What it does | Checked |
|---|---|---|
| `op_ex` | Writes an operator once for its owned and borrowed forms | Proved safe, tested |
| `repr_enum` | Enums with names and numbers | Proved safe, tested. Its enums can be proved, as described below |
| `digest` | SHA-1, HMAC-SHA-1, Base64 and hexadecimal | Proved correct, as listed below, and tested |
| `proved_hex` | Hexadecimal | Proved correct: decoding undoes encoding for any bytes |

"Proved safe" means no undefined behavior. It doesn't mean that the answers are proved right. `bazel test //...` checks all of
this, with Rattle's compiler at commit 3237c14.

### What is proved of `digest`

Each function has its contract in `src/`, beside the code. The words that the contracts use are defined in `specs/`, which states the
standards on lists of numbers, with no regard for speed. The contracts hold for every input, and none of these functions panics or runs
forever.

- **SHA-1:** `sha1` gives the hash that FIPS 180-4 defines. So does a `Sha1` that is fed in pieces, however the input is cut.
- **HMAC:** `hmac_sha1` gives what RFC 2104 defines, for a key of any length.
- **Base64:** `encode` gives the text that section 4 of RFC 4648 defines. `decode` undoes it for any bytes, and gives an error for every
  text that `encode` can't write.
- **Hexadecimal:** `encode` and `encode_upper` give two digits for each byte. `decode` undoes both, takes either case, and gives `None`
  for anything else.

`lemmas/Examples.antt` computes the standards' own examples from `specs/`, as a check that those say what the standards do.

What no contract covers:

- Which error `base64::decode` gives, and what the errors say. Only tests back that.
- Time. Nothing here runs in constant time.
- Strength. That SHA-1 is computed right doesn't make it hard to break.
- The standard allows no message of 2^64 bits or more. For one, the length in the padding is taken modulo 2^64.

SHA-1 isn't collision resistant. It is here for protocols that still ask for it.

### Proving an enum of `repr_enum`

The macro doesn't know what your crate means by its names and numbers, so it states nothing about them itself. Your crate can, in its
`specs/Impls.antt`, by giving the ghost members of the impls that the macro writes. For an enum `Quality` in `src/quality.rs`:

- `quality-impl-crate-Enumerated-for-Quality-is_named` and `quality-impl-std-fmt-Display-for-Quality-shows` say which name is written.
- `quality-impl-std-str-FromStr-for-Quality-from_str_gives` says which names are read.
- `quality-impl-TryFrom-u32-for-Quality-try_from_gives` and `quality-impl-From-Quality-for-u32-from_gives` say which numbers it has. The
  error holds the number that no variant has, as `UnknownNumber::new` promises.

## Building

Rattle has no releases, so first build its compiler, as [its README](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source)
says. Then put this folder beside that checkout, which has to be named `rattle`.

    bazel test //...    # proves every crate and runs its tests
    ./check.sh          # tests op_ex, repr_enum and digest with stable Rust, and proves nothing

`op_ex`, `repr_enum` and `digest` are in Rattle's Rust dialect, so stable Rust builds them too, once their contracts are
taken out, as `check.sh` does. `proved_hex` is in Rattle's own dialect, which only Rattle reads.

## License

MIT
