//! SHA-1 (FIPS 180-4) and HMAC (RFC 2104).

/// The 20 bytes of a SHA-1 hash.
pub type Sha1Hash = [u8; 20];

/// The size of a block. SHA-1 works through its input one block at a time.
const BLOCK: usize = 64;

/// Hashes the input in one go.
pub fn sha1(input: &[u8]) -> Sha1Hash {
    let mut hasher = Sha1::new();

    hasher.update(input);
    hasher.finish()
}

/// Authenticates a message with a key of any length.
///
/// Flow: the key is brought to the size of a block, and then hashed in front of the message, and
/// again in front of that hash. The two passes mix a different constant into the key.
pub fn hmac_sha1(key: &[u8], message: &[u8]) -> Sha1Hash {
    let mut block = [0u8; BLOCK];

    // A long key is replaced by its hash. A short one is followed by zeros.
    if key.len() > BLOCK {
        block[..20].copy_from_slice(&sha1(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }

    let mut inner = Sha1::new();
    inner.update(&block.map(|b| b ^ 0x36));
    inner.update(message);

    let mut outer = Sha1::new();
    outer.update(&block.map(|b| b ^ 0x5c));
    outer.update(&inner.finish());
    outer.finish()
}

/// A SHA-1 hash of input that arrives in pieces.
///
/// # Examples
/// ```
/// use digest::{sha1, Sha1};
///
/// let mut hasher = Sha1::new();
///
/// hasher.update(b"ab");
/// hasher.update(b"c");
/// assert_eq!(hasher.finish(), sha1(b"abc"));
/// ```
#[derive(Clone)]
pub struct Sha1 {
    /// The hash of the blocks so far, as five words.
    state: [u32; 5],
    /// The bytes that don't fill a block yet, which are the first `filled` of these.
    buffer: [u8; BLOCK],
    /// Always less than `BLOCK`, between calls.
    filled: usize,
    /// The length of the whole input so far, in bytes.
    length: u64,
}

impl Sha1 {
    /// Starts a hash of no input.
    pub fn new() -> Self {
        Self {
            state: [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0],
            buffer: [0; BLOCK],
            filled: 0,
            length: 0,
        }
    }

    /// Adds to the input.
    pub fn update(&mut self, mut input: &[u8]) {
        self.length = self.length.wrapping_add(input.len() as u64);

        // Top up the buffer until the input runs out, and hash it each time that it is full.
        while !input.is_empty() {
            let take = (BLOCK - self.filled).min(input.len());
            let (now, later) = input.split_at(take);

            self.buffer[self.filled..self.filled + take].copy_from_slice(now);
            self.filled += take;
            input = later;

            if self.filled == BLOCK {
                compress(&mut self.state, &self.buffer);
                self.filled = 0;
            }
        }
    }

    /// Ends the input and returns its hash.
    pub fn finish(mut self) -> Sha1Hash {
        // The standard counts the length in bits. Padding must not count, so read it first.
        let bits = self.length.wrapping_mul(8);

        // The padding is a one bit, then zeros up to 8 bytes before the end of a block, and then
        // the length. If fewer than 8 bytes are left after the one bit, it runs into another block.
        self.update(&[0x80]);
        while self.filled != BLOCK - 8 {
            self.update(&[0]);
        }
        self.update(&bits.to_be_bytes());

        let mut hash = [0; 20];
        for (i, word) in self.state.iter().enumerate() {
            hash[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        hash
    }
}

impl Default for Sha1 {
    fn default() -> Self {
        Self::new()
    }
}

/// Mixes one block into the state. This is the standard's section 6.1.2, with its names.
fn compress(state: &mut [u32; 5], block: &[u8; BLOCK]) {
    // The schedule starts with the block's 16 words. Each later word is made from four before it.
    let mut w = [0u32; 80];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([block[i * 4], block[i * 4 + 1], block[i * 4 + 2], block[i * 4 + 3]]);
    }
    for i in 16..80 {
        w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
    }

    let [mut a, mut b, mut c, mut d, mut e] = *state;

    for i in 0..80 {
        // Four stages of 20 rounds, each with its own function and constant.
        let (f, k) = if i < 20 {
            ((b & c) | (!b & d), 0x5A827999u32)
        } else if i < 40 {
            (b ^ c ^ d, 0x6ED9EBA1)
        } else if i < 60 {
            ((b & c) | (b & d) | (c & d), 0x8F1BBCDC)
        } else {
            (b ^ c ^ d, 0xCA62C1D6)
        };
        let next = a
            .rotate_left(5)
            .wrapping_add(f)
            .wrapping_add(e)
            .wrapping_add(k)
            .wrapping_add(w[i]);

        e = d;
        d = c;
        c = b.rotate_left(30);
        b = a;
        a = next;
    }

    for (old, new) in state.iter_mut().zip([a, b, c, d, e]) {
        *old = old.wrapping_add(new);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex;

    // From FIPS 180 and RFC 3174.
    #[test]
    fn hashes_the_standards_examples() {
        let hash = |input: &[u8]| hex::encode(&sha1(input));

        assert_eq!(hash(b""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
        assert_eq!(hash(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(
            hash(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1",
        );
        assert_eq!(hash(&[b'a'; 1_000_000]), "34aa973cd4c4daa4f61eeb2bdbad27316534016f");
    }

    // The padding takes another path at 55, 56 and 64 bytes.
    #[test]
    fn pieces_give_the_same_hash() {
        let input: Vec<u8> = (0..200u8).collect();

        for length in 0..input.len() {
            for cut in [0, length / 3, length / 2, length] {
                let mut hasher = Sha1::new();

                hasher.update(&input[..cut]);
                hasher.update(&input[cut..length]);
                assert_eq!(hasher.finish(), sha1(&input[..length]));
            }
        }
    }

    // From RFC 2202: cases 1, 2, 3 and 6, whose key is longer than a block.
    #[test]
    fn authenticates_the_standards_examples() {
        let mac = |key: &[u8], message: &[u8]| hex::encode(&hmac_sha1(key, message));

        assert_eq!(mac(&[0x0b; 20], b"Hi There"), "b617318655057264e28bc0b6fb378c8ef146be00");
        assert_eq!(
            mac(b"Jefe", b"what do ya want for nothing?"),
            "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79",
        );
        assert_eq!(mac(&[0xaa; 20], &[0xdd; 50]), "125d7342b9ac11cd91a39af48aa17b4f63f175d3");
        assert_eq!(
            mac(&[0xaa; 80], b"Test Using Larger Than Block-Size Key - Hash Key First"),
            "aa4ae5e15272d00e95705637ce8a3b55ed402112",
        );
    }
}
