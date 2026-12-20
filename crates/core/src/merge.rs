//! 三态合并（11.2）：0 allow / 1 block / 2 review；block 支配，其次 review。

/// 放行码。
pub const ALLOW: u8 = 0;
/// 拦截码。
pub const BLOCK: u8 = 1;
/// 复核码。
pub const REVIEW: u8 = 2;

/// 合并两个判定码：任一为 BLOCK 即 BLOCK；否则任一 REVIEW 即 REVIEW；否则 ALLOW。
pub fn merge_code(a: u8, b: u8) -> u8 {
    if a == BLOCK || b == BLOCK {
        BLOCK
    } else if a == REVIEW || b == REVIEW {
        REVIEW
    } else {
        ALLOW
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    #[test]
    fn block_dominates() {
        assert_eq!(merge_code(ALLOW, BLOCK), BLOCK);
        assert_eq!(merge_code(BLOCK, REVIEW), BLOCK);
        assert_eq!(merge_code(REVIEW, REVIEW), REVIEW);
        assert_eq!(merge_code(ALLOW, ALLOW), ALLOW);
    }
}
