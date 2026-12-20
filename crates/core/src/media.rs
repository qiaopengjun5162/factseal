//! 媒体元数据剥离（19.7）：纯 Rust、零依赖。剥离 JPEG 的 APP1(EXIF/GPS)/APP13/COM 段，
//! 阻断 EXIF/GPS 残留。非 JPEG 返回 None（调用方决定阻断/放行）。

/// 剥离 JPEG 元数据段（APP1/APP13/COM），返回干净字节；非 JPEG 返回 None。
pub fn strip_metadata(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let mut out = vec![0xFFu8, 0xD8];
    let mut i = 2usize;
    while i + 1 < data.len() {
        if data[i] != 0xFF {
            return None;
        }
        let marker = data[i + 1];
        if marker == 0xDA {
            // SOS：余下（含压缩数据）原样拷贝
            out.extend_from_slice(&data[i..]);
            return Some(out);
        }
        if marker == 0xD9 {
            out.extend_from_slice(&data[i..i + 2]);
            i += 2;
            continue;
        }
        if i + 4 > data.len() {
            return None;
        }
        let len = ((data[i + 2] as usize) << 8) | data[i + 3] as usize;
        if len < 2 || i + 2 + len > data.len() {
            return None;
        }
        let drop = matches!(marker, 0xE1 | 0xED | 0xFE); // APP1 / APP13 / COM
        if !drop {
            out.extend_from_slice(&data[i..i + 2 + len]);
        }
        i += 2 + len;
    }
    Some(out)
}

/// 是否含 EXIF/GPS 类元数据（APP1 "Exif" 或 APP13）。
pub fn has_metadata(data: &[u8]) -> bool {
    data.windows(4).any(|w| w == b"Exif") || data.windows(2).any(|w| w == [0xFF, 0xED])
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    fn jpeg_with_exif() -> Vec<u8> {
        let payload = b"Exif\0\0GPS-lat-long";
        let mut v = vec![0xFFu8, 0xD8];
        let len = (payload.len() + 2) as u16;
        v.extend_from_slice(&[0xFF, 0xE1, (len >> 8) as u8, len as u8]);
        v.extend_from_slice(payload);
        // 最小 SOS + EOI
        v.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xD9]);
        v
    }

    #[test]
    fn strips_exif_and_gps() {
        let j = jpeg_with_exif();
        assert!(has_metadata(&j), "构造样本应含 EXIF");
        let stripped = strip_metadata(&j).unwrap();
        assert_eq!((stripped[0], stripped[1]), (0xFF, 0xD8), "保留 SOI");
        assert!(!stripped.windows(4).any(|w| w == b"Exif"), "EXIF 应被剥离");
        assert!(!stripped.windows(3).any(|w| w == b"GPS"), "GPS 应被剥离");
        assert!(!has_metadata(&stripped));
    }

    #[test]
    fn non_jpeg_returns_none() {
        assert!(strip_metadata(b"not-a-jpeg").is_none());
    }
}
