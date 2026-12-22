# rattle-extras

General-purpose crates for [Rattle](https://github.com/anthropics/rattle), split out of a port of some Team Fortress 2 crates.

| Crate | What it does | Checked |
|---|---|---|
| `op_ex` | Writes an operator once for its owned and borrowed forms | Proved safe, tested |
| `repr_enum` | Enums with names and numbers | Proved safe, tested |
| `digest` | SHA-1, HMAC-SHA-1, Base64 and hexadecimal | Proved safe, tested |
| `proved_hex` | Hexadecimal | Proved correct: decoding undoes encoding for any bytes |

"Proved safe" means no undefined behavior. It doesn't mean that the answers are proved right. `bazel test //...` checks all of
this, with Rattle's compiler at commit 3237c14.

SHA-1 isn't collision resistant. It is here for protocols that still ask for it.

## Building

Rattle has no releases, so first build its compiler, as [its README](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source)
says. Then put this folder beside that checkout, which has to be named `rattle`.

    bazel test //...    # proves every crate and runs its tests
    ./check.sh          # tests op_ex, repr_enum and digest with stable Rust, and proves nothing

`op_ex`, `repr_enum` and `digest` are in Rattle's Rust dialect, so stable Rust builds them too. `proved_hex` has contracts, which
only Rattle reads.

## License

MIT
