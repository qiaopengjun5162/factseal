//! factseal-evidence · 存证层
//!
//! 给一段原始字节算「封签」：只要字节变一个 bit，封签就会变。
//!
//! 纯 Rust、零依赖实现 SHA-256：确定性、可复现，浏览器端用 WebCrypto 的
//! SHA-256 能算出同样的封签，第三方无需装 Rust 也能独立重算。

#![forbid(unsafe_code)]

pub mod chain;
pub mod check_states;
pub mod claim_binding;
pub mod lineage;
pub mod offline_quote_audit;
pub mod provenance_audit;
pub mod provenance_status;
pub mod trust_report;
pub mod verify_bundle;

/// 一个封签（64 位小写十六进制字符串）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seal(pub String);

impl Seal {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Seal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// SHA-256 初始哈希值（前 8 个质数平方根小数部分）。
const H0: [u32; 8] = [
    0x6a09_e667,
    0xbb67_ae85,
    0x3c6e_f372,
    0xa54f_f53a,
    0x510e_527f,
    0x9b05_688c,
    0x1f83_d9ab,
    0x5be0_cd19,
];

/// SHA-256 轮常量（前 64 个质数立方根小数部分）。
const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// 计算 SHA-256 摘要（32 字节）。
#[allow(clippy::chunks_exact_to_as_chunks)]
fn sha256(bytes: &[u8]) -> [u8; 32] {
    // 填充：先补 0x80，再补 0 到 len % 64 == 56，末尾接 8 字节大端比特长度。
    let bit_len = (bytes.len() as u64).wrapping_mul(8);
    let mut msg = bytes.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let (mut a, mut b, mut c, mut d) = (h[0], h[1], h[2], h[3]);
        let (mut e, mut f, mut g, mut hh) = (h[4], h[5], h[6], h[7]);

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// 对字节打封签（SHA-256，十六进制）。
pub fn seal(bytes: &[u8]) -> Seal {
    use std::fmt::Write as _;
    let digest = sha256(bytes);
    let mut hex = String::with_capacity(64);
    for b in digest {
        let _ = write!(hex, "{b:02x}");
    }
    Seal(hex)
}

/// 复核：重算封签，与给定值做**常量时间**比较（避免时序侧信道）。
pub fn verify(bytes: &[u8], expected: &Seal) -> bool {
    let got = seal(bytes).0;
    let a = got.as_bytes();
    let b = expected.0.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    #[test]
    fn sha256_matches_standard_vectors() {
        assert_eq!(seal(b"abc").as_str(), ABC);
        assert_eq!(seal(b"").as_str(), EMPTY);
    }

    #[test]
    fn seal_is_deterministic() {
        assert_eq!(seal(b"hello"), seal(b"hello"));
    }

    #[test]
    fn one_byte_change_breaks_seal() {
        assert_ne!(seal(b"hello"), seal(b"hellp"));
    }

    #[test]
    fn verify_roundtrip() {
        let data = br#"{"rows": 5}"#;
        let s = seal(data);
        assert!(verify(data, &s));
        assert!(!verify(br#"{"rows": 6}"#, &s));
    }

    #[test]
    fn seal_format_is_64_hex() {
        let s = seal(b"x");
        assert_eq!(s.as_str().len(), 64);
        assert!(s.as_str().chars().all(|c| c.is_ascii_hexdigit()));
    }
}

/// 封签算法版本：产物写 `algo`，复核按声明选算法（移植 assay 的教训——脱敏/格式一变，
/// 同一份输入封签就变，没有版本号会「旧证据突然不一致」或「新旧混用沉默通过」）。
pub const SEAL_ALGO_V1: &str = "v1";

/// 按声明的算法校验一段字节的封签。未声明按 v1；**未识别的版本返回 Err**，不退回 v1。
pub fn verify_tagged(algo: Option<&str>, recorded_sha: &str, bytes: &[u8]) -> Result<bool, String> {
    match algo.unwrap_or(SEAL_ALGO_V1) {
        SEAL_ALGO_V1 => Ok(seal(bytes).0 == recorded_sha),
        other => Err(format!(
            "封签算法 `{other}` 无法识别（本程序只认 `{SEAL_ALGO_V1}`）：产物可能来自更新版本"
        )),
    }
}

#[cfg(test)]
mod seal_algo_tests {
    use super::*;

    #[test]
    fn verify_tagged_ok_and_mismatch() {
        let b = b"payload";
        let s = seal(b).0;
        assert_eq!(verify_tagged(None, &s, b), Ok(true));
        assert_eq!(verify_tagged(Some("v1"), &s, b), Ok(true));
        assert_eq!(verify_tagged(Some("v1"), "deadbeef", b), Ok(false));
    }

    #[test]
    fn unknown_seal_version_is_error_not_pass() {
        assert!(verify_tagged(Some("v2"), "whatever", b"x").is_err());
    }
}
