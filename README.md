# rattle-extras

Crates for [Rattle](https://github.com/anthropics/rattle), split out of a port of some Team Fortress 2 crates. All but `tf2_schema` are
general-purpose.

| Crate | What it does | Checked |
|---|---|---|
| `op_ex` | Writes an operator once for its owned and borrowed forms | Proved safe, tested |
| `repr_enum` | Enums with names and numbers | Proved safe, tested. Its enums can be proved, as described below |
| `digest` | SHA-1, HMAC-SHA-1, Base64 and hexadecimal | Proved correct, as listed below, and tested |
| `keyvalues` | Valve's KeyValues text, the format of `items_game.txt` | Proved correct, as listed below, and tested |
| `tf2_schema` | Team Fortress 2's `items_game.txt` as types: items with their prefabs worked out, effects, attributes and ranks | Proved correct, as listed below, and tested |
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

### What is proved of `keyvalues`

It reads a text into a flat list of its keys, finds keys in it, and writes it back. A key that stands twice is kept twice. `specs/` says what
each function returns, after Valve's own code in [Source SDK 2013](https://github.com/ValveSoftware/source-sdk-2013) (`tier1/KeyValues.cpp`), and
the contracts hold for every input.

- **Reading:** `parse` gives what `specs/Tokens.antt` and `specs/Document.antt` say, which includes the error for a text that it refuses.
- **Writing:** `write` gives what `specs/Writing.antt` says: the layout that the game writes.
- **Both ways:** whatever text `parse` reads, `write` gives a text for it, and `parse` reads that as the same document (`rewrites`, in
  `lemmas/Reading.antt`). The same goes for any document that a `Builder` makes, if `write` gives a text for it (`reads_back`, in `lemmas/RoundTrip.antt`).
- **Finding:** `get` gives what stands behind the first such key, where `a` to `z` match `A` to `Z`.
- **No surprises:** none of these functions panics or runs forever. None of them calls itself, so deep blocks don't overflow the stack.

What no contract covers:

- That `specs/` says what the game does. It was written from the published code, and `lemmas/Examples.antt` computes a few texts.
- The iterator of a `Block`. It is proved safe, and tests cover the rest.
- Running out of memory.

Where it differs from the game, on purpose:

- **Conditions**, such as `[$WIN32]`, are refused, with `Error::Condition`. The game skips keys by them.
- **Broken texts** are refused. The game reports an error, and keeps what it read so far.
- **An unknown escape**, such as `\q`, keeps both characters. The game ends the string there.
- **An empty key** is kept. The game stops reading at one.
- **`#include` and `#base`** are ordinary keys here, so the caller has to load those files.
- **Numbers** stay text.

Some of the game's files are in UTF-16, such as `tf_english.txt`. Turn those into UTF-8 first.

### What is proved of `tf2_schema`

`specs/` says what each function gives, in terms of the keys that `keyvalues::parse` read, whose own contract says what those are for any
text. The contracts hold for every file, also for one that makes no sense.

- **Items:** `Schema::read`, `defindexes` and `item`. An item lies on the prefabs that it names, and those on theirs. `specs/Merging.antt`
  says how blocks lie on each other: a text replaces the text below, a block goes on top of the block below, key by key, and `a` to `z` match
  `A` to `Z`.
- **The item's own keys win:** `lemmas/Layers.antt` proves it of that definition. What an item or a prefab says itself stands,
  whatever the prefabs say, and any other key is as the prefabs have it.
- **Circles:** an item is refused just if a prefab that it leads to leads back to itself, as `lemmas/Circles.antt` proves. So a file never
  makes this run forever.
- **Reading an item:** `get`, `text`, `inside` and `names` of `Merged`, and `can`, `attribute` and `number` of `Item`.
- **The other sections:** `effects`, `attributes`, `score_types`, `levels`, `values`, `string_lookup` and `section`.
- **Names:** `Texts::get` and `named` find the text that a name such as `#TF_Weapon_Bat` stands for, `effect` the name of an effect, and
  `war_paints` the war paints by number.
  `utf8` turns the text files' UTF-16 into UTF-8, for every file.
- **Comparing tables:** `differences` gives just the rows that only one of two tables has, and nothing if they have the same rows.
- **No panics:** none of these panics or runs forever, for any file.

What no contract says:

- That the game reads the file this way. The rules are those of Valve's public Source SDK, where `econ_item_schema.cpp` works prefabs out. They
  were compared with a second reader, written in Python: for all 11,615 items of build 11191711 the two agree on all 463,697 texts.
- How long an item takes. Prefabs that name two others, which name two others, and so on, double the work at each step. The real file goes
  a few steps deep, and all of its items take 30 milliseconds.

It differs from the game in two things. The game never comes back from prefabs in a circle, and this gives an error. The game takes `0.5` or
`-1` for a yes or no as C++'s `atoi` does, and this takes whole numbers alone. The real file has only `0` and `1`.

The crate has none of the game's files or data in it. It reads the ones that come with your copy of the game.

## Building

Rattle has no releases, so first build its compiler, as [its README](https://github.com/anthropics/rattle/blob/main/rattle/README.md#building-from-source)
says. Then put this folder beside that checkout, which has to be named `rattle`.

    bazel test //...    # proves every crate and runs its tests
    ./check.sh          # tests all but proved_hex with stable Rust, and proves nothing

All but `proved_hex` are in Rattle's Rust dialect, so stable Rust builds them too, once their contracts are
taken out, as `check.sh` does. `proved_hex` is in Rattle's own dialect, which only Rattle reads.

## License

MIT
