//! PII 脱敏（纯函数、零依赖）：审计/留痕落库前擦除身份证(18位)、手机号(11位)、邮箱本地部分。
//! 脱敏在**写入前**进行，保证审计库与封签不落 PII 明文。

/// 对字符串中的身份证(18位)/手机号(11位)/邮箱本地部分做掩码。
pub fn redact(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let run = &chars[start..i];
            let n = run.len();
            let digits: String = run.iter().collect();
            if n >= 18 {
                out.push_str(&digits[..6]);
                for _ in 0..(n - 10) {
                    out.push('*');
                }
                out.push_str(&digits[n - 4..]);
            } else if n == 15 {
                // 15 位旧身份证：保留前 6 后 4，掩中间 5
                out.push_str(&digits[..6]);
                out.push_str("*****");
                out.push_str(&digits[n - 4..]);
            } else if n == 11 && run[0] == '1' {
                out.push_str(&digits[..3]);
                out.push_str("****");
                out.push_str(&digits[n - 4..]);
            } else {
                out.push_str(&digits);
            }
            continue;
        }
        if c == '@' {
            // 邮箱：把 @ 前本地部分中段掩码（保留首字符）
            let mut stack: Vec<char> = Vec::new();
            while let Some(ch) = out.pop() {
                if ch.is_alphanumeric() || ch == '.' || ch == '_' || ch == '-' {
                    stack.push(ch);
                } else {
                    out.push(ch);
                    break;
                }
            }
            stack.reverse();
            if let Some(first) = stack.first() {
                out.push(*first);
                for _ in 1..stack.len() {
                    out.push('*');
                }
            }
            out.push('@');
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    out
}

/// URL 去敏：抹掉 `scheme://user:pass@host` 的凭据段，保留 scheme 与 host。
pub fn redact_url(u: &str) -> String {
    let Some(scheme_end) = u.find("://") else {
        return u.to_string();
    };
    let rest = &u[scheme_end + 3..];
    if let Some(at) = rest.find('@') {
        let host = &rest[at + 1..];
        return format!("{}://***@{}", &u[..scheme_end], host);
    }
    u.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_id_card() {
        let r = redact("export 110101199001011234 done");
        assert!(!r.contains("110101199001011234"));
        assert!(r.contains('*'));
    }

    #[test]
    fn masks_legacy_id_15() {
        let r = redact("legacy 110101900101123 done");
        assert!(!r.contains("110101900101123"));
        assert!(r.contains("110101*****1123"));
    }

    #[test]
    fn masks_phone() {
        let r = redact("call 13800138000 now");
        assert!(!r.contains("13800138000"));
        assert!(r.contains("138****8000"));
    }

    #[test]
    fn masks_email_local() {
        let r = redact("mail alice@example.com");
        assert!(!r.contains("alice@"));
        assert!(r.contains("a****@example.com"));
    }

    #[test]
    fn redacts_url_credentials() {
        assert_eq!(
            redact_url("postgres://user:secret@host:5432/db"),
            "postgres://***@host:5432/db"
        );
        assert_eq!(redact_url("http://plain.host/x"), "http://plain.host/x");
    }

    #[test]
    fn leaves_normal_text() {
        assert_eq!(redact("refund 5000 -> ALLOW"), "refund 5000 -> ALLOW");
    }
}
