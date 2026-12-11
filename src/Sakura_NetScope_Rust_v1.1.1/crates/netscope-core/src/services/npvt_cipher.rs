//! Legacy NPVT1 container cipher (white-box AES-style transform in CTR mode).
//!
//! Ported from the MIT-licensed NPVT terminal converter reference
//! (https://github.com/TheLouisMahdi/npvt-terminal-converter,
//! Copyright (c) 2026 Mahdi Gh). The fixed tables live in `npvt_tables`;
//! this module implements the deterministic block transform, CTR-mode
//! keystream generation and the chunk decrypt/encrypt helpers used by the
//! NPVT1 / NPVTSUB1 container format:
//!
//! ```text
//! chunk = nonce(16 bytes) || ciphertext
//! ciphertext = plaintext XOR keystream(counter = nonce, block increment)
//! ```
//!
//! The same cipher is also used (with SHA-256) inside the NPVS Gen-1
//! app-key KDF; that authenticated container stays locked unless the user
//! supplies the authorized credential.

use super::npvt_tables::{MBL, TBOXES_LAST, TY_BOXES, XOR_TABLE};

const SHIFT_ORDER: [usize; 16] = [0, 5, 10, 15, 4, 9, 14, 3, 8, 13, 2, 7, 12, 1, 6, 11];

fn shift_rows_like(block: &[u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = block[SHIFT_ORDER[i]];
    }
    out
}

/// The fixed 16-byte block transform (shift-rows, two T-box rounds,
/// shift-rows again, final S-box layer). Deterministic, key embedded in
/// the extracted tables.
fn core_transform(block: &[u8; 16]) -> [u8; 16] {
    let mut buf = shift_rows_like(block);
    for i11 in 0..4usize {
        let i13 = i11 * 4;
        let (i14, i15, i16) = (i13 + 1, i13 + 2, i13 + 3);
        let i_c = TY_BOXES[i13][buf[i13] as usize] as u32;
        let i_c2 = TY_BOXES[i14][buf[i14] as usize] as u32;
        let i_c3 = TY_BOXES[i15][buf[i15] as usize] as u32;
        let i_c4 = TY_BOXES[i16][buf[i16] as usize] as u32;
        for i17 in 0..4usize {
            let i18 = i11 * 24 + i17 * 6;
            let i19 = i17 * 8;
            let i20 = 28 - i19;
            let i22 = 24 - i19;
            let n1 = ((i_c >> i20) & 15) as usize;
            let n2 = ((i_c2 >> i20) & 15) as usize;
            let n3 = ((i_c3 >> i20) & 15) as usize;
            let n4 = ((i_c4 >> i20) & 15) as usize;
            let b10 = XOR_TABLE[i18][n1][n2] as usize;
            let b11 = XOR_TABLE[i18 + 1][n3][n4] as usize;
            let m1 = ((i_c >> i22) & 15) as usize;
            let m2 = ((i_c2 >> i22) & 15) as usize;
            let m3 = ((i_c3 >> i22) & 15) as usize;
            let m4 = ((i_c4 >> i22) & 15) as usize;
            let lo = XOR_TABLE[i18 + 5][XOR_TABLE[i18 + 2][m1][m2] as usize]
                [XOR_TABLE[i18 + 3][m3][m4] as usize];
            let hi = XOR_TABLE[i18 + 4][b10][b11];
            buf[i13 + i17] = lo | (hi << 4);
        }
        let i_c5 = MBL[i13][buf[i13] as usize] as u32;
        let i_c6 = MBL[i14][buf[i14] as usize] as u32;
        let i_c7 = MBL[i15][buf[i15] as usize] as u32;
        let i_c8 = MBL[i16][buf[i16] as usize] as u32;
        for i27 in 0..4usize {
            let i28 = i11 * 24 + i27 * 6;
            let i29 = i27 * 8;
            let i30 = 28 - i29;
            let i31 = 24 - i29;
            let n1 = ((i_c5 >> i30) & 15) as usize;
            let n2 = ((i_c6 >> i30) & 15) as usize;
            let n3 = ((i_c7 >> i30) & 15) as usize;
            let n4 = ((i_c8 >> i30) & 15) as usize;
            let a1 = XOR_TABLE[i28][n1][n2] as usize;
            let a2 = XOR_TABLE[i28 + 1][n3][n4] as usize;
            let hi = XOR_TABLE[i28 + 4][a1][a2];
            let m1 = ((i_c5 >> i31) & 15) as usize;
            let m2 = ((i_c6 >> i31) & 15) as usize;
            let m3 = ((i_c7 >> i31) & 15) as usize;
            let m4 = ((i_c8 >> i31) & 15) as usize;
            let b1 = XOR_TABLE[i28 + 2][m1][m2] as usize;
            let b2 = XOR_TABLE[i28 + 3][m3][m4] as usize;
            let lo = XOR_TABLE[i28 + 5][b1][b2];
            buf[i13 + i27] = (hi << 4) | lo;
        }
    }
    let buf = shift_rows_like(&buf);
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = TBOXES_LAST[i][buf[i] as usize];
    }
    out
}

fn ctr_increment(counter: &mut [u8; 16]) {
    for i in (0..16).rev() {
        counter[i] = counter[i].wrapping_add(1);
        if counter[i] != 0 {
            break;
        }
    }
}

/// CTR-mode XOR of `data` with the keystream seeded by `nonce`.
pub fn ctr_crypt(nonce: &[u8; 16], data: &[u8]) -> Vec<u8> {
    let mut counter = *nonce;
    let mut out = Vec::with_capacity(data.len());
    let mut keystream = core_transform(&counter);
    for (i, byte) in data.iter().enumerate() {
        if i > 0 && i % 16 == 0 {
            ctr_increment(&mut counter);
            keystream = core_transform(&counter);
        }
        out.push(keystream[i % 16] ^ byte);
    }
    out
}

/// Decrypts one NPVT chunk (`nonce || ciphertext`). Fails for chunks
/// shorter than the 16-byte nonce.
pub fn decrypt_npvt_bytes(chunk: &[u8]) -> Option<Vec<u8>> {
    if chunk.len() < 16 {
        return None;
    }
    let mut nonce = [0u8; 16];
    nonce.copy_from_slice(&chunk[..16]);
    Some(ctr_crypt(&nonce, &chunk[16..]))
}

/// Encrypts one NPVT chunk with a caller-supplied nonce (tests/fixtures).
pub fn encrypt_npvt_chunk_with_nonce(nonce: &[u8; 16], plain: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(16 + plain.len());
    out.extend_from_slice(nonce);
    out.extend(ctr_crypt(nonce, plain));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vectors generated from the reference JavaScript implementation
    /// (see scripts/extract_npvt_tables.py harness): four 64-byte
    /// keystreams plus one full chunk decrypt round-trip.
    #[test]
    fn keystream_matches_reference_vectors() {
        let cases: [(&[u8; 16], [u8; 64]); 4] = [
            (
                &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                [
                    92, 29, 19, 86, 129, 198, 178, 178, 217, 45, 23, 116, 251, 169, 185, 220,
                    93, 29, 19, 86, 129, 198, 178, 71, 217, 45, 243, 116, 251, 190, 185, 220,
                    53, 29, 19, 86, 129, 198, 178, 149, 217, 45, 49, 116, 251, 58, 185, 220,
                    194, 29, 19, 86, 129, 198, 178, 194, 217, 45, 185, 116, 251, 131, 185, 220,
                ],
            ),
            (
                &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
                [
                    180, 102, 121, 23, 212, 199, 42, 43, 238, 208, 198, 31, 242, 61, 147, 141,
                    92, 102, 121, 23, 212, 199, 42, 178, 238, 208, 23, 31, 242, 169, 147, 141,
                    118, 102, 121, 23, 212, 199, 42, 210, 238, 208, 50, 31, 242, 153, 147, 141,
                    49, 102, 121, 23, 212, 199, 42, 246, 238, 208, 7, 31, 242, 77, 147, 141,
                ],
            ),
            (
                &[
                    255, 254, 253, 252, 251, 250, 249, 248, 247, 246, 245, 244, 243, 242, 241,
                    240,
                ],
                [
                    198, 143, 14, 145, 139, 169, 83, 105, 112, 148, 103, 88, 162, 166, 47, 25,
                    85, 143, 14, 145, 139, 169, 83, 11, 112, 148, 60, 88, 162, 26, 47, 25,
                    43, 143, 14, 145, 139, 169, 83, 82, 112, 148, 50, 88, 162, 136, 47, 25,
                    143, 143, 14, 145, 139, 169, 83, 128, 112, 148, 60, 88, 162, 14, 47, 25,
                ],
            ),
            (
                &[
                    0x5a, 0xa5, 0x33, 0xcc, 0x7f, 0x80, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66,
                    0x77, 0x88, 0x99, 0x0f,
                ],
                [
                    34, 254, 252, 151, 2, 10, 91, 128, 172, 251, 36, 42, 179, 242, 13, 183,
                    38, 254, 252, 151, 2, 10, 91, 206, 172, 251, 202, 42, 179, 81, 13, 183,
                    129, 254, 252, 151, 2, 10, 91, 187, 172, 251, 194, 42, 179, 52, 13, 183,
                    112, 254, 252, 151, 2, 10, 91, 149, 172, 251, 182, 42, 179, 138, 13, 183,
                ],
            ),
        ];
        for (nonce, expected) in cases {
            let ks = ctr_crypt(nonce, &[0u8; 64]);
            assert_eq!(&ks[..], &expected[..], "nonce {nonce:?}");
        }
    }

    #[test]
    fn chunk_decrypt_round_trips_reference_vector() {
        let nonce = [
            9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 15, 14, 13, 12, 11, 10,
        ];
        let plain = br#"{"hello":"npvt1","n":123}"#;
        let chunk = encrypt_npvt_chunk_with_nonce(&nonce, plain);
        let decrypted = decrypt_npvt_bytes(&chunk).expect("chunk decrypts");
        assert_eq!(decrypted, plain);
        // A wrong-length chunk must fail closed, not panic.
        assert!(decrypt_npvt_bytes(&[1u8; 8]).is_none());
    }
}
