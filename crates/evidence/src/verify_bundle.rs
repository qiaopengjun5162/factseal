//! 结论复现包校验：结论必须带可执行复核程序与钉死的原始输入。
//!
//! 提交脚本语言不限（verify.py 亦可）；本模块是 Rust 闸门，只校验
//! 包的完整性与运行结果，不执行不可信代码。执行须在沙箱中完成。

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunOutcome {
    Reproduced,
    NotReproduced,
    NotRun,
    SandboxFailed,
}

#[derive(Debug, Clone)]
pub struct VerifyBundle {
    pub finding_id: String,
    pub claim: String,
    pub finding_sha256: String,
    pub program_name: String,
    pub program_sha256: String,
    pub program_language: String,
    pub inputs: Vec<(String, String)>,
    pub expected_exit_code: i32,
    pub observed_exit_code: Option<i32>,
    pub outcome: RunOutcome,
    pub sandboxed: bool,
    pub network_disabled: bool,
    pub claims_trusted: bool,
}

fn is_sha256(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

pub fn validate(b: &VerifyBundle) -> Result<(), Vec<String>> {
    let mut e = Vec::new();
    if b.finding_id.trim().is_empty() {
        e.push("finding_id 为空".into());
    }
    if b.claim.trim().is_empty() {
        e.push("claim 为空".into());
    }
    if !is_sha256(&b.finding_sha256) {
        e.push("finding_sha256 不是 64 位小写十六进制".into());
    }
    if b.program_name.trim().is_empty() || b.program_language.trim().is_empty() {
        e.push("复核程序名/语言未声明".into());
    }
    if !is_sha256(&b.program_sha256) {
        e.push("program_sha256 不是 64 位小写十六进制".into());
    }
    if b.inputs.is_empty() {
        e.push("原始输入清单为空：无原始文件不可复核".into());
    }
    let mut names: Vec<&str> = Vec::new();
    for (name, hash) in &b.inputs {
        if name.trim().is_empty() || !is_sha256(hash) {
            e.push(format!("输入 {name} 名称或哈希不合法"));
        }
        if names.contains(&name.as_str()) {
            e.push(format!("输入 {name} 重复登记"));
        }
        names.push(name);
    }
    if b.outcome == RunOutcome::Reproduced {
        if !b.sandboxed || !b.network_disabled {
            e.push("宣称已复现但未声明沙箱且断网执行".into());
        }
        if b.observed_exit_code != Some(b.expected_exit_code) {
            e.push("宣称已复现但退出码与预期不符".into());
        }
    }
    if b.claims_trusted && b.outcome != RunOutcome::Reproduced {
        e.push("未复现的结论只记未核实，不得宣称可信".into());
    }
    if e.is_empty() {
        Ok(())
    } else {
        Err(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn good() -> VerifyBundle {
        VerifyBundle {
            finding_id: "F1".into(),
            claim: "表 2 合计错误".into(),
            finding_sha256: "a".repeat(64),
            program_name: "verify.py".into(),
            program_sha256: "b".repeat(64),
            program_language: "python".into(),
            inputs: vec![("paper.pdf".into(), "c".repeat(64))],
            expected_exit_code: 0,
            observed_exit_code: Some(0),
            outcome: RunOutcome::Reproduced,
            sandboxed: true,
            network_disabled: true,
            claims_trusted: true,
        }
    }
    #[test]
    fn reproduced_bundle_passes() {
        assert!(validate(&good()).is_ok());
    }
    #[test]
    fn python_program_allowed() {
        let mut b = good();
        b.program_language = "python".into();
        assert!(validate(&b).is_ok());
    }
    #[test]
    fn missing_inputs_rejected() {
        let mut b = good();
        b.inputs.clear();
        assert!(validate(&b).is_err());
    }
    #[test]
    fn bad_hash_rejected() {
        let mut b = good();
        b.program_sha256 = "xyz".into();
        assert!(validate(&b).is_err());
    }
    #[test]
    fn duplicate_input_rejected() {
        let mut b = good();
        b.inputs.push(("paper.pdf".into(), "d".repeat(64)));
        assert!(validate(&b).is_err());
    }
    #[test]
    fn not_run_cannot_claim_trusted() {
        let mut b = good();
        b.outcome = RunOutcome::NotRun;
        assert!(validate(&b).is_err());
    }
    #[test]
    fn not_reproduced_untrusted_ok() {
        let mut b = good();
        b.outcome = RunOutcome::NotReproduced;
        b.claims_trusted = false;
        assert!(validate(&b).is_ok());
    }
    #[test]
    fn unsandboxed_reproduction_rejected() {
        let mut b = good();
        b.sandboxed = false;
        assert!(validate(&b).is_err());
    }
    #[test]
    fn network_on_reproduction_rejected() {
        let mut b = good();
        b.network_disabled = false;
        assert!(validate(&b).is_err());
    }
    #[test]
    fn exit_code_mismatch_rejected() {
        let mut b = good();
        b.observed_exit_code = Some(1);
        assert!(validate(&b).is_err());
    }
}
