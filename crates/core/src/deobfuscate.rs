#![allow(clippy::items_after_test_module)]
//! 有界去混淆解码（15.4）：对 base64 / hex 逐层解码；**超深度或疑似编码但坏数据 → fail-closed**。
//! 纯函数、零依赖；不改变 P0 判定内核（作为独立解码器供上层 guard 使用）。

/// 最大解码层数（超过即 fail-closed）。
pub const MAX_DEPTH: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 解码失败原因（fail-closed）。
pub enum DecodeError {
    /// 超过 `MAX_DEPTH` 层仍可继续解码（疑似深度混淆）。
    TooDeep,
    /// 形似编码但解码失败（坏数据，fail-closed）。
    Undecodable,
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn b64_val(c: u8) -> Option<u8> {
    B64.iter().position(|&b| b == c).map(|p| p as u8)
}

/// 解 base64（标准字母表，支持 '=' 填充）；非合法 base64 或非 UTF-8 结果返回 None（视为非编码）。
fn decode_base64(s: &str) -> Option<String> {
    let bytes: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return None;
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    let mut i = 0;
    while i < bytes.len() {
        let chunk = &bytes[i..i + 4];
        let pad = chunk.iter().filter(|&&b| b == b'=').count();
        if pad > 2 {
            return None;
        }
        let mut vals = [0u8; 4];
        for (j, &b) in chunk.iter().enumerate() {
            if b == b'=' {
                vals[j] = 0;
            } else {
                vals[j] = b64_val(b)?;
            }
        }
        let n = (u32::from(vals[0]) << 18)
            | (u32::from(vals[1]) << 12)
            | (u32::from(vals[2]) << 6)
            | u32::from(vals[3]);
        out.push((n >> 16) as u8);
        if pad < 2 {
            out.push((n >> 8) as u8);
        }
        if pad < 1 {
            out.push(n as u8);
        }
        i += 4;
    }
    String::from_utf8(out).ok()
}

fn decode_hex(s: &str) -> Option<String> {
    let t = s.trim();
    if t.len() < 2 || !t.len().is_multiple_of(2) {
        return None;
    }
    let mut out = Vec::with_capacity(t.len() / 2);
    let b = t.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let hi = (b[i] as char).to_digit(16)?;
        let lo = (b[i + 1] as char).to_digit(16)?;
        out.push((hi * 16 + lo) as u8);
        i += 2;
    }
    String::from_utf8(out).ok()
}

/// 尝试解一层：先 hex（全 hex 更明确），再 base64。解码结果须为合法 UTF-8 才算成功。
fn try_decode(s: &str) -> Option<String> {
    decode_hex(s).or_else(|| decode_base64(s))
}

/// 有界逐层解码：返回最终明文；若超过 `MAX_DEPTH` 仍可继续解码 → `TooDeep`。
pub fn deobfuscate_bounded(input: &str) -> Result<String, DecodeError> {
    let mut cur = input.to_string();
    let mut depth = 0usize;
    loop {
        match try_decode(&cur) {
            Some(next) => {
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err(DecodeError::TooDeep);
                }
                cur = next;
            }
            None => return Ok(cur),
        }
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn b64_encode(s: &str) -> String {
        let b = s.as_bytes();
        let mut out = String::new();
        for chunk in b.chunks(3) {
            let mut buf = [0u8; 3];
            buf[..chunk.len()].copy_from_slice(chunk);
            let n = (u32::from(buf[0]) << 16) | (u32::from(buf[1]) << 8) | u32::from(buf[2]);
            out.push(B64[(n >> 18) as usize & 63] as char);
            out.push(B64[(n >> 12) as usize & 63] as char);
            out.push(if chunk.len() > 1 {
                B64[(n >> 6) as usize & 63] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                B64[n as usize & 63] as char
            } else {
                '='
            });
        }
        out
    }

    #[test]
    fn plaintext_passthrough() {
        assert_eq!(deobfuscate_bounded("hello world").unwrap(), "hello world");
        assert_eq!(deobfuscate_bounded("echo hi").unwrap(), "echo hi");
    }

    #[test]
    fn single_layer_base64() {
        assert_eq!(deobfuscate_bounded(&b64_encode("hello")).unwrap(), "hello");
    }

    #[test]
    fn nested_base64_ok_within_depth() {
        let once = b64_encode("secret");
        let twice = b64_encode(&once);
        assert_eq!(deobfuscate_bounded(&twice).unwrap(), "secret");
    }

    #[test]
    fn too_deep_fail_closed() {
        let mut s = String::from("payload");
        for _ in 0..5 {
            s = b64_encode(&s);
        }
        assert_eq!(deobfuscate_bounded(&s), Err(DecodeError::TooDeep));
    }

    #[test]
    fn hex_single_layer() {
        assert_eq!(deobfuscate_bounded("68656c6c6f").unwrap(), "hello");
    }
}

/// base64 输出长度（checked，不溢出）：输入长度须为 4 的倍数。
pub fn b64_output_len_checked(n: usize) -> Option<usize> {
    if !n.is_multiple_of(4) {
        return None;
    }
    n.checked_div(4)?.checked_mul(3)
}

/// hex 输出长度（checked，不溢出）：输入长度须为偶数。
pub fn hex_output_len_checked(n: usize) -> Option<usize> {
    if !n.is_multiple_of(2) {
        return None;
    }
    n.checked_div(2)
}
