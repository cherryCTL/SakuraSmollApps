//! NPVS Gen-1/Gen-2 creator-passphrase unlock (the "known passphrases"
//! batch path of the reference converter).
//!
//! Ported from the verified logic of the MIT-licensed NPVT terminal
//! converter reference (https://github.com/TheLouisMahdi/
//! npvt-terminal-converter, Copyright (c) 2026 Mahdi Gh), tools/
//! npvs-known-passphrases.js + the `npvsPhase2Decode` runtime.
//!
//! Security boundary (unchanged from the reference): only passphrases the
//! user already owns are tested, verbatim, in their supplied order. Nothing
//! is generated, mutated or fetched; wrong keys fail the ChaCha20-Poly1305
//! tag and the file stays locked. A match report names the user-chosen
//! label, never the secret itself.
//!
//! Crypto is implemented in-file on purpose: SHA-256 / HMAC / PBKDF2 /
//! HKDF / ChaCha20 / Poly1305 are small, fully specified and test-covered
//! by published vectors plus fixtures generated from the reference's own
//! JavaScript runtime (scripts/gen_npvs_fixtures.cjs) — this keeps the
//! workspace dependency set (and the `--locked` build) untouched.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::sync::atomic::{AtomicBool, Ordering};

use super::npv_profile::b64_decode;

// ─── SHA-256 ────────────────────────────────────────────────────────────────

const SHA_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// Compact SHA-256 with cloneable midstates (PBKDF2 re-derives the HMAC
/// pads once per run instead of once per iteration).
#[derive(Clone)]
struct Sha256 {
    state: [u32; 8],
    len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
                0x5be0cd19,
            ],
            len: 0,
            buf: [0u8; 64],
            buf_len: 0,
        }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.len = self.len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                compress(&mut self.state, &block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            compress(&mut self.state, &block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[self.buf_len..self.buf_len + data.len()].copy_from_slice(data);
            self.buf_len += data.len();
        }
    }

    fn finalize(mut self) -> [u8; 32] {
        let bit_len = self.len.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0x00]);
        }
        self.buf[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        compress(&mut self.state, &block);
        let mut out = [0u8; 32];
        for (i, word) in self.state.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
        }
        out
    }
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut w = [0u32; 64];
    for (i, chunk) in block.chunks_exact(4).enumerate() {
        w[i] = u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = h
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(SHA_K[i])
            .wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(temp1);
        d = c;
        c = b;
        b = a;
        a = temp1.wrapping_add(temp2);
    }
    state[0] = state[0].wrapping_add(a);
    state[1] = state[1].wrapping_add(b);
    state[2] = state[2].wrapping_add(c);
    state[3] = state[3].wrapping_add(d);
    state[4] = state[4].wrapping_add(e);
    state[5] = state[5].wrapping_add(f);
    state[6] = state[6].wrapping_add(g);
    state[7] = state[7].wrapping_add(h);
}

fn sha256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize()
}

// ─── HMAC / PBKDF2 / HKDF (SHA-256) ─────────────────────────────────────────

fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] {
    let mut pad = [0u8; 64];
    if key.len() > 64 {
        pad[..32].copy_from_slice(&sha256(key));
    } else {
        pad[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= pad[i];
        opad[i] ^= pad[i];
    }
    let inner = {
        let mut h = Sha256::new();
        h.update(&ipad);
        h.update(message);
        h.finalize()
    };
    let mut h = Sha256::new();
    h.update(&opad);
    h.update(&inner);
    h.finalize()
}

/// PBKDF2-HMAC-SHA256 for one 32-byte output block, with the HMAC pad
/// midstates hoisted out of the loop (the KDF dominates unlock cost at
/// hundreds of thousands of rounds).
fn pbkdf2_sha256_32(pass: &[u8], salt: &[u8], iterations: u32) -> Result<[u8; 32], UnlockError> {
    if !(1..=2_000_000).contains(&iterations) {
        return Err(UnlockError::Malformed(format!(
            "PBKDF2 iteration count {iterations} is outside the supported 1..2000000 range"
        )));
    }
    let mut pad = [0u8; 64];
    if pass.len() > 64 {
        pad[..32].copy_from_slice(&sha256(pass));
    } else {
        pad[..pass.len()].copy_from_slice(pass);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= pad[i];
        opad[i] ^= pad[i];
    }
    let ipad_state = {
        let mut h = Sha256::new();
        h.update(&ipad);
        h
    };
    let opad_state = {
        let mut h = Sha256::new();
        h.update(&opad);
        h
    };
    // U1 = HMAC(pass, salt || INT(1)); U2..UN chain on U(i-1).
    let mut u = {
        let mut block = Vec::with_capacity(salt.len() + 4);
        block.extend_from_slice(salt);
        block.extend_from_slice(&1u32.to_be_bytes());
        let mut inner = ipad_state.clone();
        inner.update(&block);
        let inner_out = inner.finalize();
        let mut outer = opad_state.clone();
        outer.update(&inner_out);
        outer.finalize()
    };
    let mut acc = u;
    for _ in 1..iterations {
        let mut inner = ipad_state.clone();
        inner.update(&u);
        let inner_out = inner.finalize();
        let mut outer = opad_state.clone();
        outer.update(&inner_out);
        u = outer.finalize();
        for (a, b) in acc.iter_mut().zip(u.iter()) {
            *a ^= *b;
        }
    }
    Ok(acc)
}

/// HKDF-SHA256 (RFC 5869) for the protocol's fixed 32-byte outputs: one
/// extract, one expand block.
fn hkdf_sha256_32(ikm: &[u8], salt: &[u8], info: &[u8]) -> [u8; 32] {
    let prk = if salt.is_empty() {
        hmac_sha256(&[0u8; 32], ikm)
    } else {
        hmac_sha256(salt, ikm)
    };
    let mut message = Vec::with_capacity(info.len() + 1);
    message.extend_from_slice(info);
    message.push(1u8);
    hmac_sha256(&prk, &message)
}

// ─── ChaCha20 block (the reference's `npvsBlock`) ──────────────────────────

fn chacha20_block(key: &[u8; 32], nonce: &[u8; 12], counter: u32) -> [u8; 64] {
    fn read32(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    }
    let mut state = [0u32; 16];
    state[0] = 0x61707865;
    state[1] = 0x3320646e;
    state[2] = 0x79622d32;
    state[3] = 0x6b206574;
    for i in 0..8 {
        state[4 + i] = read32(key, 4 * i);
    }
    state[12] = counter;
    for i in 0..3 {
        state[13 + i] = read32(nonce, 4 * i);
    }
    let mut x = state;
    fn quarter(x: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
        x[a] = x[a].wrapping_add(x[b]);
        x[d] = (x[d] ^ x[a]).rotate_left(16);
        x[c] = x[c].wrapping_add(x[d]);
        x[b] = (x[b] ^ x[c]).rotate_left(12);
        x[a] = x[a].wrapping_add(x[b]);
        x[d] = (x[d] ^ x[a]).rotate_left(8);
        x[c] = x[c].wrapping_add(x[d]);
        x[b] = (x[b] ^ x[c]).rotate_left(7);
    }
    for _ in 0..10 {
        quarter(&mut x, 0, 4, 8, 12);
        quarter(&mut x, 1, 5, 9, 13);
        quarter(&mut x, 2, 6, 10, 14);
        quarter(&mut x, 3, 7, 11, 15);
        quarter(&mut x, 0, 5, 10, 15);
        quarter(&mut x, 1, 6, 11, 12);
        quarter(&mut x, 2, 7, 8, 13);
        quarter(&mut x, 3, 4, 9, 14);
    }
    let mut out = [0u8; 64];
    for i in 0..16 {
        out[4 * i..4 * i + 4].copy_from_slice(&x[i].wrapping_add(state[i]).to_le_bytes());
    }
    out
}

fn chacha20_xor(key: &[u8; 32], nonce: &[u8; 12], from_counter: u32, data: &mut [u8]) {
    let mut counter = from_counter;
    for chunk in data.chunks_mut(64) {
        let block = chacha20_block(key, nonce, counter);
        for (byte, key_byte) in chunk.iter_mut().zip(block.iter()) {
            *byte ^= *key_byte;
        }
        counter = counter.wrapping_add(1);
    }
}

// ─── Poly1305 (26-bit limbs, poly1305-donna structure) ─────────────────────

/// Poly1305 as the reference's BigInt formula computes it: every 16-byte
/// group (the final partial one zero-padded with a 1 byte appended) is
/// absorbed and multiplied; the result is reduced mod 2^130-5, then
/// clamped mod 2^128 and offset by the key's second half.
fn poly1305(message: &[u8], key: &[u8; 32]) -> [u8; 16] {
    fn read32(bytes: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    }
    let mask: u64 = 0x3ff_ffff;
    // r = key[0..16] clamped, in 26-bit limbs.
    let r = [
        read32(key, 0) & 0x3ff_ffff,
        (read32(key, 3) >> 2) & 0x3ff_ff03,
        (read32(key, 6) >> 4) & 0x3ff_c0ff,
        (read32(key, 9) >> 6) & 0x3f0_3fff,
        (read32(key, 12) >> 8) & 0x00f_ffff,
    ];
    // s = key[16..32] little-endian, one 32-bit word per limb add below.
    let s = [
        read32(key, 16) as u64,
        read32(key, 20) as u64,
        read32(key, 24) as u64,
        read32(key, 28) as u64,
    ];
    let mut h = [0u64; 5];

    fn absorb(h: &mut [u64; 5], block: &[u8; 16], hibit: u64) {
        fn read32(bytes: &[u8], offset: usize) -> u64 {
            u32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ]) as u64
        }
        let mask: u64 = 0x3ff_ffff;
        let (b0, b1, b2, b3) = (
            read32(block, 0),
            read32(block, 4),
            read32(block, 8),
            read32(block, 12),
        );
        h[0] = (h[0] & mask) + (b0 & mask);
        h[1] = (h[1] & mask) + ((b0 >> 26) | ((b1 << 6) & mask));
        h[2] = (h[2] & mask) + ((b1 >> 20) | ((b2 << 12) & mask));
        h[3] = (h[3] & mask) + ((b2 >> 14) | ((b3 << 18) & mask));
        h[4] = (h[4] & mask) + (b3 >> 8) + hibit;
    }

    fn multiply(h: &mut [u64; 5], r: &[u32; 5]) {
        let mask: u64 = 0x3ff_ffff;
        let d = [
            h[0] * r[0] as u64
                + h[1] * (5 * r[4]) as u64
                + h[2] * (5 * r[3]) as u64
                + h[3] * (5 * r[2]) as u64
                + h[4] * (5 * r[1]) as u64,
            h[0] * r[1] as u64
                + h[1] * r[0] as u64
                + h[2] * (5 * r[4]) as u64
                + h[3] * (5 * r[3]) as u64
                + h[4] * (5 * r[2]) as u64,
            h[0] * r[2] as u64
                + h[1] * r[1] as u64
                + h[2] * r[0] as u64
                + h[3] * (5 * r[4]) as u64
                + h[4] * (5 * r[3]) as u64,
            h[0] * r[3] as u64
                + h[1] * r[2] as u64
                + h[2] * r[1] as u64
                + h[3] * r[0] as u64
                + h[4] * (5 * r[4]) as u64,
            h[0] * r[4] as u64
                + h[1] * r[3] as u64
                + h[2] * r[2] as u64
                + h[3] * r[1] as u64
                + h[4] * r[0] as u64,
        ];
        // Running-accumulator carry (donna semantics: each incoming carry
        // joins the limb BEFORE the next shift, so nothing is dropped).
        let mut t = d[0];
        h[0] = t & mask;
        t >>= 26;
        t += d[1];
        h[1] = t & mask;
        t >>= 26;
        t += d[2];
        h[2] = t & mask;
        t >>= 26;
        t += d[3];
        h[3] = t & mask;
        t >>= 26;
        t += d[4];
        h[4] = t & mask;
        t >>= 26;
        // 2^130 ≡ 5 (mod p): the overflow limb folds back into h0.
        h[0] += t * 5;
        let c = h[0] >> 26;
        h[0] &= mask;
        h[1] += c;
    }

    let mut chunks = message.chunks_exact(16);
    let mut block = [0u8; 16];
    for full in chunks.by_ref() {
        block.copy_from_slice(full);
        absorb(&mut h, &block, 1u64 << 24);
        multiply(&mut h, &r);
    }
    let rest = chunks.remainder();
    if !rest.is_empty() {
        block = [0u8; 16];
        block[..rest.len()].copy_from_slice(rest);
        block[rest.len()] = 1;
        absorb(&mut h, &block, 0);
        multiply(&mut h, &r);
    }

    // Fully carry h one last time (same running style).
    let mut t = h[0];
    h[0] = t & mask;
    t >>= 26;
    t += h[1];
    h[1] = t & mask;
    t >>= 26;
    t += h[2];
    h[2] = t & mask;
    t >>= 26;
    t += h[3];
    h[3] = t & mask;
    t >>= 26;
    t += h[4];
    h[4] = t & mask;
    t >>= 26;
    h[0] += t * 5;
    let c = h[0] >> 26;
    h[0] &= mask;
    h[1] += c;

    // Compute h + -p; select it when h >= p, keep h otherwise.
    let g0 = h[0] + 5;
    let c = g0 >> 26;
    let g0 = g0 & mask;
    let g1 = h[1] + c;
    let c = g1 >> 26;
    let g1 = g1 & mask;
    let g2 = h[2] + c;
    let c = g2 >> 26;
    let g2 = g2 & mask;
    let g3 = h[3] + c;
    let c = g3 >> 26;
    let g3 = g3 & mask;
    let g4 = (h[4] + c) as i64 - (1i64 << 26);
    if g4 >= 0 {
        h[0] = g0;
        h[1] = g1;
        h[2] = g2;
        h[3] = g3;
        h[4] = g4 as u64;
    }

    // h mod 2^128 in LE u32 words, then + s (mod 2^128).
    let w0 = (h[0] | h[1] << 26) as u32;
    let w1 = ((h[1] >> 6) | h[2] << 20) as u32;
    let w2 = ((h[2] >> 12) | h[3] << 14) as u32;
    let w3 = ((h[3] >> 18) | h[4] << 8) as u32;
    let mut f = w0 as u64 + s[0];
    let out0 = f as u32;
    f = w1 as u64 + s[1] + (f >> 32);
    let out1 = f as u32;
    f = w2 as u64 + s[2] + (f >> 32);
    let out2 = f as u32;
    f = w3 as u64 + s[3] + (f >> 32);
    let out3 = f as u32;
    let mut out = [0u8; 16];
    out[0..4].copy_from_slice(&out0.to_le_bytes());
    out[4..8].copy_from_slice(&out1.to_le_bytes());
    out[8..12].copy_from_slice(&out2.to_le_bytes());
    out[12..16].copy_from_slice(&out3.to_le_bytes());
    out
}

fn pad16(len: usize) -> usize {
    (16 - len % 16) % 16
}

/// Reference `npvsOpen`: ChaCha20-Poly1305 with the tag appended to the
/// ciphertext and the Poly1305 input `aad | pad | data | pad | le64(len)…`.
fn aead_open(
    key: &[u8; 32],
    nonce: &[u8; 12],
    sealed: &[u8],
    aad: &[u8],
) -> Result<Vec<u8>, UnlockError> {
    if sealed.len() < 16 {
        return Err(UnlockError::Malformed(
            "invalid authenticated encryption parameters".into(),
        ));
    }
    let data = &sealed[..sealed.len() - 16];
    let tag = &sealed[sealed.len() - 16..];
    let mut mac_input = Vec::with_capacity(aad.len() + data.len() + 64);
    mac_input.extend_from_slice(aad);
    mac_input.extend(std::iter::repeat(0u8).take(pad16(aad.len())));
    mac_input.extend_from_slice(data);
    mac_input.extend(std::iter::repeat(0u8).take(pad16(data.len())));
    mac_input.extend_from_slice(&(aad.len() as u64).to_le_bytes());
    mac_input.extend_from_slice(&(data.len() as u64).to_le_bytes());
    let otk_block = chacha20_block(key, nonce, 0);
    let mut otk = [0u8; 32];
    otk.copy_from_slice(&otk_block[..32]);
    let expected = poly1305(&mac_input, &otk);
    let mut different = 0u8;
    for (a, b) in tag.iter().zip(expected.iter()) {
        different |= a ^ b;
    }
    if different != 0 {
        return Err(UnlockError::WrongCredential);
    }
    let mut out = data.to_vec();
    chacha20_xor(key, nonce, 1, &mut out);
    Ok(out)
}

/// Test/fixture counterpart of `aead_open` — the encrypt side exists so
/// regression fixtures can be built; the unlock path only ever reads.
pub fn aead_seal_for_tests(key: &[u8; 32], nonce: &[u8; 12], plain: &[u8], aad: &[u8]) -> Vec<u8> {
    let mut data = plain.to_vec();
    chacha20_xor(key, nonce, 1, &mut data);
    let mut mac_input = Vec::with_capacity(aad.len() + data.len() + 64);
    mac_input.extend_from_slice(aad);
    mac_input.extend(std::iter::repeat(0u8).take(pad16(aad.len())));
    mac_input.extend_from_slice(&data);
    mac_input.extend(std::iter::repeat(0u8).take(pad16(data.len())));
    mac_input.extend_from_slice(&(aad.len() as u64).to_le_bytes());
    mac_input.extend_from_slice(&(data.len() as u64).to_le_bytes());
    let otk_block = chacha20_block(key, nonce, 0);
    let mut otk = [0u8; 32];
    otk.copy_from_slice(&otk_block[..32]);
    let tag = poly1305(&mac_input, &otk);
    let mut sealed = data;
    sealed.extend_from_slice(&tag);
    sealed
}

// ─── passphrase candidate model ─────────────────────────────────────────────

/// One user-owned NPV creator passphrase: a chosen name, a chosen icon
/// glyph and the exact secret (verbatim, never mutated). Label and icon
/// are presentation-only — unlock reports name the label, never the
/// secret.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NpvPassphrase {
    pub label: String,
    /// A single glyph from the GUI's fixed icon palette.
    #[serde(default)]
    pub icon: String,
    pub secret: String,
}

/// Reference limits: 256 characters per secret, no control characters;
/// the batch list caps at 128 unique values.
pub const PASSPHRASE_MAX_LEN: usize = 256;
pub const PASSPHRASE_LIST_MAX: usize = 128;

impl NpvPassphrase {
    pub fn valid_secret(secret: &str) -> bool {
        !secret.is_empty()
            && secret.chars().count() <= PASSPHRASE_MAX_LEN
            && !secret.chars().any(|c| c.is_control())
    }
}

// ─── envelope parsing (Gen-1 / Gen-2) ───────────────────────────────────────

#[derive(Debug)]
pub enum UnlockError {
    /// The container's unlock method is not creator-passphrase.
    NotApplicable(&'static str),
    /// The tag check failed — wrong or damaged credential.
    WrongCredential,
    /// Structural problem (truncated/invalid envelope).
    Malformed(String),
}

impl std::fmt::Display for UnlockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnlockError::NotApplicable(method) => {
                write!(f, "container unlocks via {method}, not a creator passphrase")
            }
            UnlockError::WrongCredential => write!(
                f,
                "authentication failed (wrong key, damaged file or modified ciphertext)"
            ),
            UnlockError::Malformed(reason) => write!(f, "malformed NPVS container: {reason}"),
        }
    }
}

/// The passphrase-method key block shared by both generations:
/// salt(16) + wrap(60 = nonce 12 || dek 32+tag 16) + PBKDF2 rounds.
struct PassphraseBlock {
    salt: Vec<u8>,
    wrap: Vec<u8>,
    iterations: u32,
}

/// Result of a successful authenticated unlock.
pub enum UnlockedPayload {
    /// Gen-1: the decrypted body as UTF-8 (JSON document or plain text —
    /// the caller runs it through the standard content pipeline).
    Gen1Text(String),
    /// Gen-2: the substituted configs array from the authenticated
    /// sentinel table.
    Gen2Configs(Vec<Value>),
}

pub struct UnlockedNpvs {
    pub generation: u8,
    pub payload: UnlockedPayload,
}

fn read_be32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

fn read_be16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_be_bytes([bytes[offset], bytes[offset + 1]])
}

/// Extracts the passphrase key block from a Gen-1 (versions 0/1) envelope.
fn gen1_passphrase_block(bytes: &[u8]) -> Result<PassphraseBlock, UnlockError> {
    if bytes.len() < 9 + 16 + 64 {
        return Err(UnlockError::Malformed("truncated Gen-1 envelope".into()));
    }
    let header_length = read_be32(bytes, 5) as usize;
    if !(2..=bytes.len() - 9 - 16 - 64).contains(&header_length) {
        return Err(UnlockError::Malformed("invalid Gen-1 header length".into()));
    }
    let header: Map<String, Value> = serde_json::from_slice(&bytes[9..9 + header_length])
        .map_err(|_| UnlockError::Malformed("invalid Gen-1 JSON header".into()))?;
    let Some(Value::Object(locked)) = header.get("passphrase") else {
        return Err(UnlockError::NotApplicable("an app-key or recipient key"));
    };
    let kdf = locked.get("kdf").and_then(Value::as_str).unwrap_or_default();
    if kdf != "pbkdf2-hmac-sha256" {
        return Err(UnlockError::Malformed(format!(
            "unsupported Gen-1 passphrase KDF '{kdf}'"
        )));
    }
    let iterations = locked
        .get("iters")
        .and_then(Value::as_u64)
        .ok_or_else(|| UnlockError::Malformed("Gen-1 iteration count missing".into()))?;
    if !(1..=2_000_000).contains(&iterations) {
        return Err(UnlockError::Malformed(
            "Gen-1 iteration count outside the supported range".into(),
        ));
    }
    let salt = b64_decode(locked.get("salt").and_then(Value::as_str).unwrap_or_default())
        .ok_or_else(|| UnlockError::Malformed("invalid Gen-1 salt encoding".into()))?;
    let wrap = b64_decode(locked.get("wrap").and_then(Value::as_str).unwrap_or_default())
        .ok_or_else(|| UnlockError::Malformed("invalid Gen-1 wrap encoding".into()))?;
    if salt.len() != 16 || wrap.len() != 60 {
        return Err(UnlockError::Malformed("invalid Gen-1 passphrase block".into()));
    }
    Ok(PassphraseBlock {
        salt,
        wrap,
        iterations: iterations as u32,
    })
}

/// Extracts the passphrase key block from a Gen-2 (version 5, method 1)
/// envelope.
fn gen2_passphrase_block(bytes: &[u8]) -> Result<PassphraseBlock, UnlockError> {
    if bytes.len() < 9 + 135 + 16 + 64 {
        return Err(UnlockError::Malformed("truncated Gen-2 envelope".into()));
    }
    let length = read_be32(bytes, 5) as usize;
    if !(135..=bytes.len() - 9 - 16 - 64).contains(&length) {
        return Err(UnlockError::Malformed("invalid Gen-2 header length".into()));
    }
    let header = &bytes[9..9 + length];
    if header[0] != 1 {
        return Err(UnlockError::Malformed(
            "unsupported Gen-2 header revision".into(),
        ));
    }
    let method = header[50];
    let recipient_count = read_be16(header, 51) as usize;
    if method > 2 || recipient_count > 1024 {
        return Err(UnlockError::Malformed(
            "invalid Gen-2 unlock method or recipient list".into(),
        ));
    }
    if method != 1 {
        return Err(UnlockError::NotApplicable(match method {
            0 => "a recipient private key",
            _ => "an authorized Gen-2 AppKey",
        }));
    }
    let off = 53 + recipient_count * 125;
    if off + 80 + 4 > length {
        return Err(UnlockError::Malformed("truncated Gen-2 key block".into()));
    }
    let iterations = read_be32(header, off);
    if !(1..=2_000_000).contains(&iterations) {
        return Err(UnlockError::Malformed(
            "Gen-2 iteration count outside the supported range".into(),
        ));
    }
    let salt = header[off + 4..off + 20].to_vec();
    let wrap = header[off + 20..off + 80].to_vec();
    Ok(PassphraseBlock {
        salt,
        wrap,
        iterations,
    })
}

fn passphrase_block(bytes: &[u8]) -> Result<(u8, PassphraseBlock), UnlockError> {
    if bytes.len() < 9 || !bytes.starts_with(b"NPVS") {
        return Err(UnlockError::Malformed("not an NPVS container".into()));
    }
    match bytes[4] {
        0 | 1 => Ok((1, gen1_passphrase_block(bytes)?)),
        5 => Ok((2, gen2_passphrase_block(bytes)?)),
        v => Err(UnlockError::Malformed(format!(
            "unsupported NPVS version {v}"
        ))),
    }
}

/// PBKDF2 derive + the wrapped-DEK tag check — the reference's "does this
/// key match at all" probe.
fn derive_dek(block: &PassphraseBlock, passphrase: &str) -> Result<[u8; 32], UnlockError> {
    let kdk = pbkdf2_sha256_32(passphrase.as_bytes(), &block.salt, block.iterations)?;
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&block.wrap[..12]);
    let dek = aead_open(&kdk, &nonce, &block.wrap[12..], &block.salt)?;
    if dek.len() != 32 {
        return Err(UnlockError::Malformed(
            "invalid decrypted key length".into(),
        ));
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&dek);
    Ok(key)
}

/// Gen-1 authenticated decrypt: the whole sealed body opens under the DEK
/// with the JSON header bytes as AAD; the plaintext is JSON or plain text.
fn unlock_gen1(bytes: &[u8], dek: &[u8; 32]) -> Result<String, UnlockError> {
    let header_length = read_be32(bytes, 5) as usize;
    let nonce_offset = 9 + header_length;
    let body_length = read_be32(bytes, nonce_offset + 12) as usize;
    if body_length < 16 || nonce_offset + 16 + body_length + 64 != bytes.len() {
        return Err(UnlockError::Malformed("invalid Gen-1 body length".into()));
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&bytes[nonce_offset..nonce_offset + 12]);
    let sealed = &bytes[nonce_offset + 16..nonce_offset + 16 + body_length];
    let header_bytes = &bytes[9..9 + header_length];
    let plain = aead_open(dek, &nonce, sealed, header_bytes)?;
    String::from_utf8(plain)
        .map_err(|_| UnlockError::Malformed("Gen-1 payload is not valid UTF-8".into()))
}

/// One decrypted NPF field record.
struct Gen2Row {
    seq: u16,
    sealed: Vec<u8>,
}

/// Gen-2 (method 1) authenticated decrypt: sealed metadata, the per-field
/// HKDF records and the 65535 config sentinel table.
fn unlock_gen2(bytes: &[u8], dek: &[u8; 32]) -> Result<UnlockedPayload, UnlockError> {
    let length = read_be32(bytes, 5) as usize;
    let header = &bytes[9..9 + length];
    let recipient_count = read_be16(header, 51) as usize;
    let wrap_off = 53 + recipient_count * 125 + 80;
    let meta_length = read_be32(header, wrap_off) as usize;
    if meta_length < 16 || wrap_off + 4 + meta_length != length {
        return Err(UnlockError::Malformed(
            "invalid Gen-2 sealed metadata size".into(),
        ));
    }
    let meta = &header[wrap_off + 4..];
    let prefix = header[..wrap_off].to_vec();
    let body_off = 9 + length;
    let body_length = read_be32(bytes, body_off + 12) as usize;
    if body_length < 38 || body_off + 16 + body_length + 64 != bytes.len() {
        return Err(UnlockError::Malformed("invalid Gen-2 body length".into()));
    }
    let body = &bytes[body_off + 16..body_off + 16 + body_length];
    if body[0..4] != [78, 80, 70, 1] {
        return Err(UnlockError::Malformed("invalid NPF record magic".into()));
    }
    let mut nonce = [0u8; 12];
    nonce.copy_from_slice(&bytes[body_off..body_off + 12]);
    let content_id = &body[4..36];
    let num = read_be16(body, 36) as usize;
    let mut rows = Vec::new();
    let mut pos = 38usize;
    let mut seen = std::collections::HashSet::new();
    for _ in 0..num {
        if pos + 6 > body.len() {
            return Err(UnlockError::Malformed("truncated NPF record header".into()));
        }
        let seq = read_be16(body, pos);
        let size = read_be16(body, pos + 4) as usize;
        if size < 16 || pos + 6 + size > body.len() || !seen.insert(seq) {
            return Err(UnlockError::Malformed("invalid or repeated NPF record".into()));
        }
        rows.push(Gen2Row {
            seq,
            sealed: body[pos + 6..pos + 6 + size].to_vec(),
        });
        pos += 6 + size;
    }
    let tail = body.len() - pos;
    if tail != 0 && tail != 32 {
        return Err(UnlockError::Malformed("unsupported NPF trailer length".into()));
    }

    // Metadata: HKDF(dek, nonce, "NPVS-v5/metadata"), AAD = header prefix.
    let meta_key = hkdf_sha256_32(dek, &nonce, b"NPVS-v5/metadata");
    let metadata = aead_open(&meta_key, &nonce, meta, &prefix)?;
    let metadata_text = String::from_utf8_lossy(&metadata).to_string();
    if serde_json::from_str::<Value>(&metadata_text).is_err() {
        return Err(UnlockError::Malformed(
            "authenticated metadata is not valid JSON".into(),
        ));
    }

    // Fields: HKDF(dek, contentID, "NPV-fields-v1/field/"||BE16(seq)),
    // AAD = "NPV-fields-v1/record/"||contentID||BE16(seq)||BE32(len-16).
    let mut fields: std::collections::HashMap<u16, Vec<u8>> = std::collections::HashMap::new();
    let zero_nonce = [0u8; 12];
    for row in rows {
        let mut info = b"NPV-fields-v1/field/".to_vec();
        info.extend_from_slice(&row.seq.to_be_bytes());
        let field_key = hkdf_sha256_32(dek, content_id, &info);
        let mut aad = b"NPV-fields-v1/record/".to_vec();
        aad.extend_from_slice(content_id);
        aad.extend_from_slice(&row.seq.to_be_bytes());
        aad.extend_from_slice(&((row.sealed.len() - 16) as u32).to_be_bytes());
        let plain = aead_open(&field_key, &zero_nonce, &row.sealed, &aad)?;
        fields.insert(row.seq, plain);
    }
    let Some(sentinel) = fields.get(&65535) else {
        return Err(UnlockError::Malformed(
            "authenticated config sentinel table missing".into(),
        ));
    };
    let sentinel_text = String::from_utf8_lossy(sentinel).to_string();
    let doc: Value = serde_json::from_str(&sentinel_text)
        .map_err(|_| UnlockError::Malformed("invalid authenticated config sentinel table".into()))?;
    let Some(configs) = doc.get("configs").and_then(Value::as_array) else {
        return Err(UnlockError::Malformed(
            "authenticated config table is empty".into(),
        ));
    };
    let substituted = configs
        .iter()
        .map(|cfg| substitute_value(cfg, &fields))
        .collect();
    Ok(UnlockedPayload::Gen2Configs(substituted))
}

/// Reference `npvsSubstitute`: integers that name a field row become the
/// unwrapped field text, strings get their `npvs1:` sentinels decoded,
/// containers recurse.
fn substitute_value(value: &Value, fields: &std::collections::HashMap<u16, Vec<u8>>) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(index) = number.as_u64().and_then(|i| u16::try_from(i).ok()) {
                if let Some(bytes) = fields.get(&index) {
                    return Value::String(unwrap_field_text(bytes));
                }
            }
            value.clone()
        }
        Value::String(text) => Value::String(decode_sentinels(text)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| substitute_value(item, fields))
                .collect(),
        ),
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| (key.clone(), substitute_value(item, fields)))
                .collect(),
        ),
        _ => value.clone(),
    }
}

/// Reference `npvsDecodeSentinels`: `npvs1:<b64>` inlines become their
/// decoded UTF-8 (failed decodes stay verbatim).
fn decode_sentinels(text: &str) -> String {
    if !text.contains("npvs1:") {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find("npvs1:") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 6..];
        let token: String = after
            .chars()
            .take_while(|c| {
                c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '_' | '=' | '-')
            })
            .collect();
        if token.is_empty() {
            out.push_str("npvs1:");
            rest = after;
            continue;
        }
        match b64_decode(&token).and_then(|bytes| String::from_utf8(bytes).ok()) {
            Some(decoded) => {
                out.push_str(&decoded);
                rest = &after[token.len()..];
            }
            None => {
                out.push_str("npvs1:");
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Reference `npvsUnwrapFieldText`: trim, JSON-string unwrap, sentinel
/// decode.
fn unwrap_field_text(bytes: &[u8]) -> String {
    let value = String::from_utf8_lossy(bytes).trim().to_string();
    if value.starts_with('"') && value.ends_with('"') && value.len() >= 2 {
        if let Ok(Value::String(text)) = serde_json::from_str::<Value>(&value) {
            return decode_sentinels(&text);
        }
    }
    decode_sentinels(&value)
}

// ─── public unlock API ──────────────────────────────────────────────────────

/// Verifies one exact user-supplied passphrase against the container.
pub fn unlock_with_passphrase(bytes: &[u8], passphrase: &str) -> Result<UnlockedNpvs, UnlockError> {
    let (generation, block) = passphrase_block(bytes)?;
    let dek = derive_dek(&block, passphrase)?;
    let payload = match generation {
        1 => UnlockedPayload::Gen1Text(unlock_gen1(bytes, &dek)?),
        _ => unlock_gen2(bytes, &dek)?,
    };
    Ok(UnlockedNpvs { generation, payload })
}

/// Tries the user's passphrases in order. `Ok(None)` = every candidate was
/// checked and none matched (the file stays locked); the progress callback
/// reports `(attempt_index, total)`; the cancel flag is honoured between
/// the costly KDF rounds.
pub fn try_passphrases(
    bytes: &[u8],
    candidates: &[NpvPassphrase],
    cancel: Option<&AtomicBool>,
    mut progress: Option<&mut dyn FnMut(usize, usize)>,
) -> Result<Option<(usize, UnlockedNpvs)>, UnlockError> {
    let (generation, block) = passphrase_block(bytes)?;
    let total = candidates.len();
    for (index, candidate) in candidates.iter().enumerate() {
        if cancel.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Ok(None);
        }
        if let Some(report) = progress.as_mut() {
            report(index + 1, total);
        }
        if !NpvPassphrase::valid_secret(&candidate.secret) {
            continue;
        }
        let Ok(dek) = derive_dek(&block, &candidate.secret) else {
            continue;
        };
        let payload = match generation {
            1 => UnlockedPayload::Gen1Text(unlock_gen1(bytes, &dek)?),
            _ => unlock_gen2(bytes, &dek)?,
        };
        return Ok(Some((index, UnlockedNpvs { generation, payload })));
    }
    Ok(None)
}

// ─── author information (the message the NPV tool shows on load) ────────────

/// The human-readable identity card of an NPVS container: the load-time
/// message the NPV tool shows, plus the structural facts readable without
/// unlocking anything. Serializable so it can ride
/// [`crate::services::configs::FileConversionResult`] to the GUI.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NpvsAuthorInfo {
    pub generation: u8,
    pub version: u8,
    /// Advertised unlock method labels, inspection-readable.
    pub unlock_methods: Vec<String>,
    /// `label → text` rows (the note/message fields of the plaintext Gen-1
    /// header; generation facts for Gen-2).
    pub fields: Vec<(String, String)>,
}

/// Gen-1 header keys that carry a load-time message from the creator.
/// The crypto blocks (appKey/passphrase/recipients) are never surfaced.
const AUTHOR_NOTE_KEYS: &[&str] = &[
    "message",
    "note",
    "author",
    "creator",
    "title",
    "label",
    "description",
    "comment",
    "app",
    "created",
    "website",
    "contact",
];

pub fn author_information(bytes: &[u8]) -> Option<NpvsAuthorInfo> {
    if bytes.len() < 9 || !bytes.starts_with(b"NPVS") {
        return None;
    }
    match bytes[4] {
        0 | 1 => {
            let header_length = read_be32(bytes, 5) as usize;
            if bytes.len() < 9 + header_length + 16 + 64 || header_length < 2 {
                return None;
            }
            let Ok(Value::Object(header)) =
                serde_json::from_slice::<Value>(&bytes[9..9 + header_length])
            else {
                return None;
            };
            let mut methods = Vec::new();
            if header.get("appKey").is_some_and(Value::is_object) {
                methods.push("app-key".to_string());
            }
            if header.get("passphrase").is_some_and(Value::is_object) {
                methods.push("creator-passphrase".to_string());
            }
            let recipient_count = header
                .get("recipients")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            if recipient_count > 0 {
                methods.push("recipient-private-key".to_string());
            }
            let mut fields = Vec::new();
            for key in AUTHOR_NOTE_KEYS {
                if let Some(value) = header.get(*key) {
                    let text = match value {
                        Value::String(text) => text.clone(),
                        Value::Number(number) => number.to_string(),
                        Value::Bool(flag) => flag.to_string(),
                        _ => continue,
                    };
                    if !text.trim().is_empty() {
                        fields.push((key.to_string(), text));
                    }
                }
            }
            if let Some(passphrase) = header.get("passphrase").and_then(Value::as_object) {
                if let Some(iters) = passphrase.get("iters").and_then(Value::as_u64) {
                    fields.push(("kdf rounds".to_string(), iters.to_string()));
                }
            }
            Some(NpvsAuthorInfo {
                generation: 1,
                version: bytes[4],
                unlock_methods: methods,
                fields,
            })
        }
        5 => {
            let length = read_be32(bytes, 5) as usize;
            if length < 53 || 9 + length > bytes.len() {
                return None;
            }
            let header = &bytes[9..9 + length];
            if header[0] != 1 {
                return None;
            }
            let method = header[50].min(2);
            let recipient_count = read_be16(header, 51);
            let mut fields = Vec::new();
            let mut config_id = [0u8; 16];
            config_id.copy_from_slice(&header[1..17]);
            fields.push(("config id".to_string(), hex(&config_id)));
            fields.push(("recipients".to_string(), recipient_count.to_string()));
            if method == 1 {
                let off = 53 + recipient_count as usize * 125;
                if off + 4 <= length {
                    fields.push(("kdf rounds".to_string(), read_be32(header, off).to_string()));
                }
            }
            let body_off = 9 + length;
            if body_off + 16 + 64 <= bytes.len() {
                let body_length = read_be32(bytes, body_off + 12) as usize;
                fields.push(("encrypted body".to_string(), format!("{body_length} bytes")));
            }
            Some(NpvsAuthorInfo {
                generation: 2,
                version: 5,
                unlock_methods: vec![match method {
                    0 => "recipient-private-key",
                    1 => "creator-passphrase",
                    _ => "app-key",
                }
                .to_string()],
                fields,
            })
        }
        _ => None,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ─── reference-generated fixtures (scripts/gen_npvs_fixtures.cjs) ──────────

/// Containers the reference's own JavaScript runtime built and unlocked
/// (`npvsPhase2Decode` verified "unlocked · creator-passphrase" on both).
/// They ride the crate's unit tests so the Rust port is cross-checked
/// against the reference implementation, not just against itself.
#[cfg(test)]
pub(crate) mod test_vectors {
    pub const PASSPHRASE: &str = "creator-secret-7";

    pub const GEN1_HEX: &str = "4e50565301000000f77b226e6f7465223a226c6f61642d74696d65206e6f74652066726f6d2074686520617574686f72222c22617574686f72223a226669787475726520617574686f72222c2270617373706872617365223a7b226b6466223a2270626b6466322d686d61632d736861323536222c2273616c74223a22662f4a7a5a47686d73754a532f66336f4a464f7768673d3d222c2277726170223a2244642f7a795a2f595862435148717959584a34356a4368317873753156594f4147472b4d734e337153664b726e5348692b2f796e625642434f626d374d7a78367464555477422b3551684f7034483547222c226974657273223a36303030307d7d14067fa48d5b0a0bdd4ea1d500000108fbbd54edf04f1773a6d3c1215382f30a6d0d11a81242998802968a2a94255498a307500a22344a3e407f6690ebfb49a6b0176618a6339527f7ad5a7db84b332a8072a2415d6a86065d3926edd80ee41072e9a8b0ee77872a31cbcc8ebdfcdf744aa49f0267c57fb5e1aa022c8d3e6780344f336be6b2ed4c12f426fe741f8f79bb2e5ba3d91dd816664486252e8ce4d8516415a4db5fd496cd83ed4a915cd89266f615db9709141a81949c9ea58bf1f9291ba106925cc9b3eba9e96b846f52819ad4ed343163c65c741086fbc143ccc057940f2e477b545f0dc5828603af8ce8697858526f214dfd6cf8116596ecd8460243283b5ce80316928cb059e8768d642e4e43db8a12a43688426ca9dfbba60b0d0879e5102940c2146f47abcf823eb7c6cc47f3f24a289277b0fc204cb3ef462856f91267e8c79063000d40a5ae5b0b2820d76724e63285";

    pub const GEN2_HEX: &str = "4e50565305000000b801aa6c69f04c4f12ca17efb25430354b410000000000000000000000000000000000000000000000000000000000000000000100000000ea60e38418957b5de8ec8bf1ef4804051526e1ccb1f5a238d22919cab86eb097db4cf9918fb0bb96324f77537dcf7a2f82dad4c23ffb0c9ebf25636fb42bfa9734b41033dba40ab2dad92ad453700000002f15d005f6a2032d0e76b8c3bab87228ae20e1529480182f255faedc481ef1b7aa6f8682c64013bfc26f481685b4b5f99e13d76b8afc05187233eec6000000ca4e504601952dd789a62ca1876582c6112c660ec331ef8afed5b91bc961623abd741fd346000200010000002001ae1a617933ff6a3ce41d6dde5c4a7ca189ef8564bff7c8720c77210393eec2ffff0000005877c0cc1ad627fef11d2348dcc8eebfa208b003449ac6bc892c61d906fa92876c41fd1525babbed1e5533dc464e022a587fbc7e8d6acb6df57c27321555a539b6f9d6ab59a8a8a4606e88da544a0c7b28d4f0a6a326dfd93cc8207dadc975e853212542f039c76e490f9cc94d21faa97573f88c64b00728adec3ae79a341a8a169f5f18257699778dcc121d98fe8aa9e90dd6a58991428e726fb87e969735de7e546ac478fa24b71828104e6658a7492cb286b8bd40dbaf34";

    pub fn hex_bytes(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex digit"))
            .collect()
    }

    pub fn gen1_container() -> Vec<u8> {
        hex_bytes(GEN1_HEX)
    }

    pub fn gen2_container() -> Vec<u8> {
        hex_bytes(GEN2_HEX)
    }
}

// ─── tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::test_vectors::{self, gen1_container, gen2_container};
    use super::*;

    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }

    fn hex_to_bytes(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn sha256_matches_fips180_vectors() {
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let long = vec![b'a'; 1_000];
        assert_eq!(
            hex(&sha256(&long)),
            "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
        );
        // Buffering paths across block boundaries.
        for size in [55usize, 56, 63, 64, 65, 127, 128, 129, 200] {
            let data = vec![b'x'; size];
            let via_chunks = {
                let mut h = Sha256::new();
                h.update(&data[..size / 3]);
                h.update(&data[size / 3..]);
                h.finalize()
            };
            assert_eq!(sha256(&data), via_chunks, "chunked update at {size}");
        }
    }

    #[test]
    fn hmac_matches_rfc4231() {
        let key = [0x0bu8; 20];
        assert_eq!(
            hex(&hmac_sha256(&key, b"Hi There")),
            "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
        );
        let long_key = vec![0xaau8; 131];
        assert_eq!(
            hex(&hmac_sha256(
                &long_key,
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "60e431591ee0b67f0d8a26aacbf5b77f8e0bc6213728c5140546040f0ee37f54"
        );
    }

    #[test]
    fn pbkdf2_matches_published_vectors() {
        let cases: [(&str, &str, u32, &str); 3] = [
            ("password", "salt", 1, "120fb6cffcf8b32c43e7225256c4f837a86548c92ccc35480805987cb70be17b"),
            ("password", "salt", 2, "ae4d0c95af6b46d32d0adff928f06dd02a303f8ef3c251dfd6e2d85a95474c43"),
            ("password", "salt", 4096, "c5e478d59288c841aa530db6845c4c8d962893a001ce4e11a4963873aa98134a"),
        ];
        for (pass, salt, iters, expected) in cases {
            let out = pbkdf2_sha256_32(pass.as_bytes(), salt.as_bytes(), iters).unwrap();
            assert_eq!(hex(&out), expected, "{pass}/{salt}/{iters}");
        }
        assert!(pbkdf2_sha256_32(b"p", b"s", 0).is_err());
        assert!(pbkdf2_sha256_32(b"p", b"s", 2_000_001).is_err());
    }

    #[test]
    fn hkdf_matches_rfc5869_case1() {
        let ikm = [0x0bu8; 22];
        let salt: Vec<u8> = (0x00u8..=0x0c).collect();
        let info: Vec<u8> = (0xf0u8..=0xf9).collect();
        let okm = hkdf_sha256_32(&ikm, &salt, &info);
        assert_eq!(
            hex(&okm),
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf"
        );
    }

    /// Block vector generated from the reference's own `npvsBlock`.
    #[test]
    fn chacha20_block_matches_reference_vector() {
        let mut key = [0u8; 32];
        key.copy_from_slice(&(0u8..32).collect::<Vec<u8>>());
        let mut nonce = [0u8; 12];
        nonce.copy_from_slice(&[
            0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x00, 0x4a, 0x00, 0x00, 0x00, 0x00,
        ]);
        let block = chacha20_block(&key, &nonce, 1);
        assert_eq!(
            hex(&block),
            "10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4e\
             d2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e"
        );
    }

    /// RFC 8439 §2.5.2 plus a random key/message pair through the
    /// reference's `npvsPoly1305`.
    #[test]
    fn poly1305_matches_reference_and_rfc8439() {
        let msg = b"Cryptographic Forum Research Group";
        let rfc_key = hex_to_bytes(
            "85d6be7857556d337f4452fe42d506a80103808afb0db2fd4abff6af4149f51b",
        );
        let mut key = [0u8; 32];
        key.copy_from_slice(&rfc_key);
        assert_eq!(
            hex(&poly1305(msg, &key)),
            "a8061dc1305136c6c22b8baf0c0127a9"
        );
        let random_key = hex_to_bytes(
            "f593203240bdd9c45436dc76a1f6d53b33e833d8c35902ff4bb000192c8a4552",
        );
        key.copy_from_slice(&random_key);
        assert_eq!(
            hex(&poly1305(msg, &key)),
            "01d4fac443a6729e4f33f7c6bc9f151f"
        );
        // Partial-block paths (0, 1, 15, 17 bytes) must not panic and must
        // differ from each other.
        let samples: [(&[u8], &str); 4] = [
            (b"", "empty"),
            (b"x", "one"),
            (&msg[..15], "fifteen"),
            (&msg[..17], "seventeen"),
        ];
        let mut tags = Vec::new();
        for (data, label) in samples {
            let tag = hex(&poly1305(data, &key));
            assert_eq!(tag.len(), 32, "{label}");
            assert!(!tags.contains(&tag), "{label} must be distinct");
            tags.push(tag);
        }
    }

    #[test]
    fn aead_open_seal_round_trip_and_tag_check() {
        let key = [7u8; 32];
        let nonce = [9u8; 12];
        let aad = b"header bytes";
        let plain = b"{\"hello\":\"npvs\"}";
        let sealed = aead_seal_for_tests(&key, &nonce, plain, aad);
        assert_eq!(sealed.len(), plain.len() + 16);
        assert_eq!(aead_open(&key, &nonce, &sealed, aad).unwrap(), plain);
        // Wrong AAD, key, nonce and damaged ciphertext all fail the tag.
        assert!(matches!(
            aead_open(&key, &nonce, &sealed, b"other aad"),
            Err(UnlockError::WrongCredential)
        ));
        assert!(aead_open(&[8u8; 32], &nonce, &sealed, aad).is_err());
        assert!(aead_open(&key, &[8u8; 12], &sealed, aad).is_err());
        let mut damaged = sealed.clone();
        damaged[0] ^= 1;
        assert!(aead_open(&key, &nonce, &damaged, aad).is_err());
        // Tag-only ciphertext is fine; shorter than a tag is malformed.
        let empty = aead_seal_for_tests(&key, &nonce, b"", aad);
        assert_eq!(
            aead_open(&key, &nonce, &empty, aad).unwrap(),
            Vec::<u8>::new()
        );
        assert!(matches!(
            aead_open(&key, &nonce, &sealed[..15], aad),
            Err(UnlockError::Malformed(_))
        ));
    }

    #[test]
    fn sentinels_decode_like_the_reference() {
        let plain = "vless://uuid@host:443?x=1#remarks";
        let token = crate::services::npv_profile::b64_text_nopad_pub(plain);
        let wrapped = format!("npvs1:{token}");
        assert_eq!(decode_sentinels(&wrapped), plain);
        assert_eq!(
            decode_sentinels(&format!("a npvs1:{token} b npvs1:{token} c")),
            format!("a {plain} b {plain} c")
        );
        // Invalid tokens stay verbatim.
        assert_eq!(decode_sentinels("npvs1:!!!"), "npvs1:!!!");
        assert_eq!(decode_sentinels("no sentinels here"), "no sentinels here");
        // Quoted field text unwraps like npvsUnwrapFieldText.
        let quoted = format!("\"{wrapped}\"");
        assert_eq!(unwrap_field_text(quoted.as_bytes()), plain);
        assert_eq!(unwrap_field_text(b"  plain value  "), "plain value");
    }

    // ─── reference-generated envelope fixtures ───────────────────────────

    fn candidate(label: &str, secret: &str) -> NpvPassphrase {
        NpvPassphrase {
            label: label.to_string(),
            icon: "✿".into(),
            secret: secret.to_string(),
        }
    }

    #[test]
    fn gen1_fixture_unlocks_with_the_right_passphrase() {
        let bytes = gen1_container();
        assert!(matches!(
            unlock_with_passphrase(&bytes, "wrong"),
            Err(UnlockError::WrongCredential)
        ));
        let unlocked = unlock_with_passphrase(&bytes, test_vectors::PASSPHRASE).unwrap();
        assert_eq!(unlocked.generation, 1);
        let UnlockedPayload::Gen1Text(text) = unlocked.payload else {
            panic!("gen-1 payload");
        };
        assert!(text.contains("gen1.example"));
        assert!(text.contains("reality"));
    }

    #[test]
    fn gen1_try_passphrases_walks_in_order_and_cancels() {
        let bytes = gen1_container();
        let candidates = [
            candidate("one", "a"),
            candidate("two", "b"),
            candidate("main", test_vectors::PASSPHRASE),
            candidate("four", "d"),
        ];
        let mut seen = Vec::new();
        let outcome = try_passphrases(
            &bytes,
            &candidates,
            None,
            Some(&mut |attempt, total| seen.push((attempt, total))),
        )
        .unwrap();
        let (index, unlocked) = outcome.expect("the third candidate matches");
        assert_eq!(index, 2);
        assert_eq!(unlocked.generation, 1);
        assert_eq!(seen, vec![(1, 4), (2, 4), (3, 4)]);
        // No match reports Ok(None).
        let duds = [candidate("x", "nope")];
        assert!(try_passphrases(&bytes, &duds, None, None).unwrap().is_none());
        // Cancel stops before any KDF round.
        let cancel = AtomicBool::new(true);
        assert!(
            try_passphrases(&bytes, &candidates, Some(&cancel), None)
                .unwrap()
                .is_none()
        );
        // Invalid secrets are skipped without an attempt count.
        let junk = [candidate("empty", "")];
        assert!(try_passphrases(&bytes, &junk, None, None).unwrap().is_none());
    }

    #[test]
    fn gen1_author_information_reads_the_load_message() {
        let bytes = gen1_container();
        let info = author_information(&bytes).unwrap();
        assert_eq!(info.generation, 1);
        assert!(info.unlock_methods.contains(&"creator-passphrase".to_string()));
        let note = info
            .fields
            .iter()
            .find(|(key, _)| key == "note")
            .map(|(_, value)| value.clone())
            .unwrap();
        assert_eq!(note, "load-time note from the author");
        assert!(info
            .fields
            .iter()
            .any(|(key, value)| key == "author" && value == "fixture author"));
        assert!(info
            .fields
            .iter()
            .any(|(key, _)| key == "kdf rounds"));
    }

    #[test]
    fn gen2_fixture_unlocks_and_substitutes_fields() {
        let bytes = gen2_container();
        assert!(matches!(
            unlock_with_passphrase(&bytes, "wrong"),
            Err(UnlockError::WrongCredential)
        ));
        let unlocked = unlock_with_passphrase(&bytes, test_vectors::PASSPHRASE).unwrap();
        assert_eq!(unlocked.generation, 2);
        let UnlockedPayload::Gen2Configs(configs) = unlocked.payload else {
            panic!("gen-2 payload");
        };
        assert_eq!(configs.len(), 1);
        assert_eq!(
            configs[0].get("remarks").and_then(Value::as_str),
            Some("field one text")
        );
        assert_eq!(
            configs[0].get("address").and_then(Value::as_str),
            Some("gen2.example:8443")
        );
    }

    #[test]
    fn gen2_author_information_is_structural_only() {
        let bytes = gen2_container();
        let info = author_information(&bytes).unwrap();
        assert_eq!(info.generation, 2);
        assert_eq!(info.unlock_methods, vec!["creator-passphrase".to_string()]);
        assert!(info.fields.iter().any(|(key, _)| key == "config id"));
        assert!(info.fields.iter().any(|(key, _)| key == "kdf rounds"));
        // Nothing in the fields leaks the passphrase or plaintext.
        let joined = info
            .fields
            .iter()
            .map(|(_, value)| value.as_str())
            .collect::<String>();
        assert!(!joined.contains(test_vectors::PASSPHRASE));
        assert!(!joined.contains("field one text"));
    }

    #[test]
    fn not_applicable_methods_report_honestly() {
        // Gen-1 with only an appKey block: passphrases cannot apply.
        let header = serde_json::json!({
            "appKey": {"kdf": "wbaes-ctr-sha256", "keyId": 1, "salt": "AAAAAAAAAAAAAAAAAAAAAA==", "wrap": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"}
        });
        let header_bytes = serde_json::to_vec(&header).unwrap();
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"NPVS");
        bytes.push(0u8);
        bytes.extend_from_slice(&(header_bytes.len() as u32).to_be_bytes());
        bytes.extend_from_slice(&header_bytes);
        bytes.extend(std::iter::repeat(0u8).take(16 + 16 + 64));
        assert!(matches!(
            unlock_with_passphrase(&bytes, "any"),
            Err(UnlockError::NotApplicable(_))
        ));
        // Malformed / non-NPVS inputs fail closed.
        assert!(matches!(
            unlock_with_passphrase(b"NPVT1 whatever", "any"),
            Err(UnlockError::Malformed(_))
        ));
        assert!(author_information(b"NPVT1 whatever").is_none());
        assert!(author_information(b"NPVS\x07").is_none());
    }
}
