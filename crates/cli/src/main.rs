//! factseal-cli · 编排层
//! 只做参数解析和调用，业务逻辑都在 core / evidence。

#![forbid(unsafe_code)]

use std::process::ExitCode;

use factseal_core::{Claim, Verdict};
use factseal_evidence::Seal;

mod mcp;

fn usage() -> String {
    [
        "factseal — 给 AI 的结论打一个可复核的事实封签",
        "",
        "用法:",
        "  factseal decide <op> <金额元> [--pii] [--channel cli|mcp|web]  操作执行前合规判定",
        "  factseal receipt <op> <金额元> [--pii]   输出判定收据（证明/假设/不覆盖 + 封签）",
        "  factseal guard-cmd <shell命令>   拦截危险 shell 操作（命令链拆分、最坏胜出）",
        "  factseal decide-policy <policy.toml> <op> <金额元> [--pii]  按策略文件判定",
        "  factseal guard-flow <tool:detail> ...   跨工具数据流检测（读敏感->外发拦截）",
        "  factseal guard-file <read|write|edit|delete> <path>   敏感路径保护（.env/.ssh/.git/hooks）",
        "  factseal integrate <claude|cursor|codearts>  打印 MCP 集成配置",
        "  factseal demo                    一拦一放 + 审计链 演示（可直接录屏）",
        "  factseal proof  展示离线证明结论（Lean 对账 + Kani 存档，不实时运行）",
        "  factseal check  <file.csv>        按规则体检：声明字段数 vs 实际列数",
        "  factseal audit  <answer> <source> 审计 AI 回答：数字必须能在原始材料里找到",
        "  factseal seal   <file>            给文件算一个封签（十六进制）",
        "  factseal verify <file> <seal>     复核：重算封签并比对",
    ]
    .join("\n")
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("-h") | Some("--help") | Some("help") => {
            println!("{}", usage());
            ExitCode::SUCCESS
        }
        Some("decide") => cmd_decide(&args[1..]),
        Some("receipt") => cmd_receipt(&args[1..]),
        Some("guard-cmd") => cmd_guard_cmd(&args[1..]),
        Some("decide-policy") => cmd_decide_policy(&args[1..]),
        Some("guard-flow") => cmd_guard_flow(&args[1..]),
        Some("guard-file") => cmd_guard_file(&args[1..]),
        Some("integrate") => cmd_integrate(&args[1..]),
        Some("demo") => cmd_demo(),
        Some("proof") => cmd_proof(&args[1..]),
        Some("mcp") => {
            mcp::serve();
            ExitCode::SUCCESS
        }
        Some("check") => cmd_check(&args[1..]),
        Some("audit") => cmd_audit(&args[1..]),
        Some("seal") => cmd_seal(&args[1..]),
        Some("verify") => cmd_verify(&args[1..]),
        Some(other) => {
            eprintln!("未知子命令: {other}\n");
            println!("{}", usage());
            ExitCode::from(2)
        }
    }
}

/// 解析 decide 参数：`<op> <金额元> [--pii] [--channel cli|mcp|web]`。
fn parse_decide_args(args: &[String]) -> Result<(String, i64, bool, String), ExitCode> {
    let mut op_type: Option<String> = None;
    let mut amount_yuan: i64 = 0;
    let mut pii = false;
    let mut channel = String::from("cli");
    let mut pos = 0usize;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--pii" => pii = true,
            "--channel" => {
                if let Some(v) = it.next() {
                    channel = v.clone();
                } else {
                    eprintln!("--channel 需要一个值：cli | mcp | web");
                    return Err(ExitCode::from(2));
                }
            }
            other => {
                if pos == 0 {
                    op_type = Some(other.to_string());
                    pos = 1;
                } else if pos == 1 {
                    match other.parse::<i64>() {
                        Ok(v) => {
                            amount_yuan = v;
                            pos = 2;
                        }
                        Err(_) => {
                            eprintln!("金额需为整数（元）：{other}");
                            return Err(ExitCode::from(2));
                        }
                    }
                }
            }
        }
    }
    match op_type {
        Some(o) => Ok((o, amount_yuan, pii, channel)),
        None => {
            eprintln!("decide 需要 <op_type> <金额元> [--pii] [--channel cli|mcp|web]");
            Err(ExitCode::from(2))
        }
    }
}

/// 打印判定并给出退出码（ALLOW=0 / REVIEW=3 / BLOCK=1）。
fn print_decision(
    op: &factseal_core::gate::OperationRequest,
    decision: &factseal_core::gate::Decision,
    seal: &str,
) -> ExitCode {
    println!(
        "操作 {}  金额 {} 分  PII={}  渠道 {}",
        op.kind.as_str(),
        op.amount_cents,
        op.contains_pii,
        op.channel
    );
    println!("封签 {}:{}", factseal_evidence::SEAL_ALGO_V1, seal);
    match decision {
        factseal_core::gate::Decision::Allow => {
            println!("决策 ALLOW  放行");
            ExitCode::SUCCESS
        }
        factseal_core::gate::Decision::Review(m) => {
            println!("决策 REVIEW  待人工复核：{m}");
            ExitCode::from(3)
        }
        factseal_core::gate::Decision::Block(m) => {
            println!("决策 BLOCK  已拦截：{m}");
            ExitCode::FAILURE
        }
    }
}

/// 操作执行前的合规判定：AI 要动手前先问它，放行 / 拦截 / 待复核。
fn cmd_decide(args: &[String]) -> ExitCode {
    use factseal_core::gate::{canonical_op, decide, OpKind, OperationRequest};
    let (op_type, amount_yuan, pii, channel) = match parse_decide_args(args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let op = OperationRequest {
        kind: OpKind::from_str(&op_type),
        amount_cents: amount_yuan.saturating_mul(100),
        contains_pii: pii,
        channel,
    };
    let canon = canonical_op(&op);
    let seal = factseal_evidence::seal(canon.as_bytes()).0;
    let decision = decide(&op);
    print_decision(&op, &decision, &seal)
}

/// demo 的判定标签（带对齐空格，保持演示输出格式）。
fn demo_tag(d: &factseal_core::gate::Decision) -> &'static str {
    use factseal_core::gate::Decision;
    match d {
        Decision::Allow => "ALLOW ",
        Decision::Block(_) => "BLOCK ",
        Decision::Review(_) => "REVIEW",
    }
}

/// 逐条过闸并追加审计链，返回审计日志。
fn run_demo_ops(
    ops: &[(factseal_core::gate::OpKind, i64, bool, &'static str)],
) -> Vec<factseal_evidence::chain::AuditEntry> {
    use factseal_core::gate::{decide, OperationRequest};
    use factseal_evidence::chain;
    let mut log: Vec<chain::AuditEntry> = Vec::new();
    for (kind, cents, pii, desc) in ops {
        let op = OperationRequest {
            kind: *kind,
            amount_cents: *cents,
            contains_pii: *pii,
            channel: "cli".into(),
        };
        let d = decide(&op);
        let tag = demo_tag(&d);
        println!("[{}] {} → {}", tag, desc, d);
        log = chain::append(
            &log,
            &format!("{} | {} -> {}", desc, kind.as_str(), tag.trim()),
        );
    }
    log
}

/// 打印审计链（追加式，任一环被改即断）。
fn print_audit_chain(log: &[factseal_evidence::chain::AuditEntry]) {
    println!("\n=== 审计链（追加式，前封签相接，任一环被改即断）===");
    for e in log {
        let head = if e.seal.len() >= 12 {
            &e.seal[..12]
        } else {
            &e.seal[..]
        };
        println!(" #{:<2} seal={}  {}", e.seq, head, e.action);
    }
}

fn cmd_demo() -> ExitCode {
    use factseal_core::gate::OpKind;
    use factseal_evidence::chain;
    let ops = [
        (OpKind::Refund, 500_000i64, false, "客户申请退款 5000 元"),
        (OpKind::Refund, 5_000_000i64, false, "AI 发起退款 50000 元"),
        (OpKind::Export, 0i64, true, "导出含身份证号的数据"),
        (OpKind::Other, 0i64, false, "执行 rm -rf / 删库脚本"),
    ];
    println!("=== 鉴真·合规闸门 演示：AI 每次动手前先过闸门 ===\n");
    let log = run_demo_ops(&ops);
    print_audit_chain(&log);
    match chain::verify(&log) {
        Ok(()) => {
            println!("\n审计链校验: OK（{} 条，首尾封签相连，可复核）", log.len());
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("\n审计链校验失败: {e}");
            ExitCode::FAILURE
        }
    }
}

/// 展示离线证明结论（Lean 独立规格对账 + Kani 离线存档），不实时运行 Lean/Kani。
fn cmd_proof(args: &[String]) -> ExitCode {
    if args.iter().any(|a| a == "--json") {
        let p = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../proofs/proof-receipt.json"
        );
        return match std::fs::read_to_string(p) {
            Ok(text) => {
                println!("{text}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("缺证明收据 {p}：{e}");
                ExitCode::FAILURE
            }
        };
    }
    use factseal_core::gate::{decide, Decision, OpKind, OperationRequest};

    fn tag(d: &Decision) -> &'static str {
        match d {
            Decision::Allow => "allow",
            Decision::Block(_) => "block",
            Decision::Review(_) => "review",
        }
    }

    println!("=== 鉴真·合规闸门 · 证明结论（离线存档）===\n");

    // 1) Lean 独立规格 ↔ Rust 实现：穷举对账（读 lean/parity_table.csv，用 Rust 现算比对）
    let parity_path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../lean/parity_table.csv");
    let mut parity_ok = false;
    match std::fs::read_to_string(parity_path) {
        Ok(text) => {
            let mut checked = 0usize;
            let mut bad = 0usize;
            for line in text.lines().skip(1) {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() != 4 {
                    bad += 1;
                    continue;
                }
                let op = OperationRequest {
                    kind: OpKind::from_str(parts[0]),
                    amount_cents: parts[1].parse::<i64>().unwrap_or(0),
                    contains_pii: parts[2].parse::<bool>().unwrap_or(false),
                    channel: "parity".to_string(),
                };
                if tag(&decide(&op)) != parts[3] {
                    bad += 1;
                }
                checked += 1;
            }
            if bad == 0 && checked > 0 {
                parity_ok = true;
                println!("[Lean 对账] PASS  {checked} 组组合，Lean 独立规格 == Rust 实现");
            } else {
                println!("[Lean 对账] FAIL  {checked} 组中 {bad} 组不一致");
            }
        }
        Err(_) => {
            println!("[Lean 对账] 缺 lean/parity_table.csv（先 cd lean && lake exe parity > parity_table.csv）");
        }
    }

    // 2) Kani 有界模型检查：读离线存档（本机未装 Kani 时按离线预跑方案）
    let kani_ok = match std::fs::read_to_string("out/kani-report.txt") {
        Ok(r)
            if r.contains("no counterexample")
                || r.contains("Proof passed")
                || r.contains("VERIFICATION SUCCESSFUL") =>
        {
            println!("[Kani 证明] PASS  离线存档确认：Proof passed, no counterexample");
            true
        }
        Ok(_) => {
            println!("[Kani 证明] 存档存在但未含通过结论（见 out/kani-report.txt）");
            false
        }
        Err(_) => {
            println!("[Kani 证明] 离线存档缺失（out/kani-report.txt）—— 需有网机器 cargo kani 预跑后存档（tasks 8.3）");
            false
        }
    };

    println!();
    if parity_ok && kani_ok {
        println!("证明结论: Proof passed, no counterexample");
        ExitCode::SUCCESS
    } else if parity_ok {
        println!("证明结论: Lean 对账已通过；Kani 离线存档缺失 → 未完全证明（诚实标注，不谎报）");
        ExitCode::from(3)
    } else {
        println!("证明结论: 未通过（详见上）");
        ExitCode::FAILURE
    }
}

/// 解析 receipt 参数：`<op> <金额元> [--pii] [--channel X]`。
fn parse_receipt_args(args: &[String]) -> Result<(String, i64, bool, String), ExitCode> {
    let mut op_type: Option<String> = None;
    let mut amount_yuan: i64 = 0;
    let mut pii = false;
    let mut channel = String::from("cli");
    let mut pos = 0usize;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--pii" => pii = true,
            "--channel" => {
                if let Some(v) = it.next() {
                    channel = v.clone();
                }
            }
            other => {
                if pos == 0 {
                    op_type = Some(other.to_string());
                    pos = 1;
                } else if pos == 1 {
                    match other.parse::<i64>() {
                        Ok(v) => {
                            amount_yuan = v;
                            pos = 2;
                        }
                        Err(_) => {
                            eprintln!("金额必须为整数：{other}");
                            return Err(ExitCode::from(2));
                        }
                    }
                }
            }
        }
    }
    match op_type {
        Some(o) => Ok((o, amount_yuan, pii, channel)),
        None => {
            eprintln!("receipt 需要 <op_type> <金额元> [--pii]");
            Err(ExitCode::from(2))
        }
    }
}

/// 人类可读收据：已机械验证 / 依赖假设 / 不覆盖 三栏（与 --json 收据同源信息）。
fn print_receipt_human(
    op: &factseal_core::gate::OperationRequest,
    d: &factseal_core::gate::Decision,
    seal: &str,
) {
    println!("================ 判定收据 (Receipt) ================");
    println!(
        "操作: {}  {} 分  PII={}  渠道 {}",
        op.kind.as_str(),
        op.amount_cents,
        op.contains_pii,
        op.channel
    );
    println!("判定: {d}");
    println!(
        "封签: {}:{}  (任何人可重算复核)",
        factseal_evidence::SEAL_ALGO_V1,
        seal
    );
    println!();
    println!("[已机械验证 · Proven]");
    println!("  - 判定由 Rust 纯函数内核算出，同输入必同结论（确定性）");
    println!("  - 内核经 Kani 证明：任意输入不 panic、结论必属 allow/block/review");
    println!("  - 规则经 Lean 独立规格 + 穷举对账：实现忠实于独立规格（非同一份代码自证）");
    println!("  - 封签输入格式唯一权威、SHA-256 公开算法，任何人可复算");
    println!();
    println!("[依赖假设 · Assumed]");
    println!("  - 规则本身（退款上限 / PII 导出必拦等）由合规官/法务正确给出");
    println!("  - 部署方已将闸门挂在 AI 执行前钩子，AI 未绕过");
    println!();
    println!("[不覆盖 · Not covered]");
    println!("  - 规则是否符合现实业务/法律（形式化不证，归人）");
    println!("  - 工具链(rustc / lean / kani / CBMC)自身缺陷");
}

/// 判定收据（借鉴 google/anneal 的 receipt：把"已证明 / 依赖假设 / 不覆盖"分栏摊开）。
fn cmd_receipt(args: &[String]) -> ExitCode {
    use factseal_core::gate::{canonical_op, decide, OpKind, OperationRequest};
    let (op_type, amount_yuan, pii, channel) = match parse_receipt_args(args) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let op = OperationRequest {
        kind: OpKind::from_str(&op_type),
        amount_cents: amount_yuan.saturating_mul(100),
        contains_pii: pii,
        channel,
    };
    let canon = canonical_op(&op);
    let seal = factseal_evidence::seal(canon.as_bytes()).0;
    let d = decide(&op);
    if args.iter().any(|a| a == "--json") {
        println!(
            "{}",
            factseal_core::receipt::receipt_json(
                &op,
                factseal_evidence::SEAL_ALGO_V1,
                &seal,
                factseal_core::receipt::decision_tag(&d),
                &d.to_string()
            )
        );
        return ExitCode::SUCCESS;
    }
    print_receipt_human(&op, &d, &seal);
    ExitCode::SUCCESS
}

/// 危险命令护栏（借鉴 cc-safety-net / laya-guard）：命令链拆分、最坏胜出。
fn cmd_guard_cmd(args: &[String]) -> ExitCode {
    use factseal_core::cmdguard::{check, CmdVerdict};
    let cmd = args.join(" ");
    if cmd.trim().is_empty() {
        eprintln!("guard-cmd 需要一条命令，例如: factseal guard-cmd \"rm -rf /\"");
        return ExitCode::from(2);
    }
    println!("命令: {cmd}");
    match check(&cmd) {
        CmdVerdict::Allow => {
            println!("判定 ALLOW  允许执行");
            ExitCode::SUCCESS
        }
        CmdVerdict::Review(r) => {
            println!("判定 REVIEW  需人工确认（命中规则: {r}）");
            ExitCode::from(3)
        }
        CmdVerdict::Block(r) => {
            println!("判定 BLOCK  已拦截（命中规则: {r}）");
            ExitCode::FAILURE
        }
    }
}

/// 读取并解析策略文件（保留原错误文案/退出码）。
fn load_policy(path: &str) -> Result<factseal_core::policy::Policy, ExitCode> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("读策略失败 {path}: {e}");
            return Err(ExitCode::FAILURE);
        }
    };
    match factseal_core::policy::Policy::parse(&text) {
        Ok(p) => Ok(p),
        Err(e) => {
            eprintln!("策略解析失败: {e}");
            Err(ExitCode::from(2))
        }
    }
}

/// 解析策略判定的操作参数：`<op> <金额元> [--pii]`。
fn parse_policy_op_args(rest: &[String]) -> Result<(String, i64, bool), ExitCode> {
    let mut op_type: Option<String> = None;
    let mut yuan: i64 = 0;
    let mut pii = false;
    let mut pos = 0;
    for a in rest {
        match a.as_str() {
            "--pii" => pii = true,
            other => {
                if pos == 0 {
                    op_type = Some(other.to_string());
                    pos = 1;
                } else if pos == 1 {
                    match other.parse::<i64>() {
                        Ok(v) => {
                            yuan = v;
                            pos = 2;
                        }
                        Err(_) => {
                            eprintln!("金额需为整数（元）：{other}");
                            return Err(ExitCode::from(2));
                        }
                    }
                }
            }
        }
    }
    match op_type {
        Some(o) => Ok((o, yuan, pii)),
        None => {
            eprintln!("缺 <op>");
            Err(ExitCode::from(2))
        }
    }
}

/// 打印策略判定并给出退出码。
fn print_policy_decision(
    path: &str,
    policy: &factseal_core::policy::Policy,
    op: &factseal_core::gate::OperationRequest,
) -> ExitCode {
    println!(
        "策略: {}（退款上限 {} 分；白名单 {:?}）",
        path, policy.refund_cap_cents, policy.allowed_ops
    );
    match factseal_core::gate::decide_with_policy(op, policy) {
        factseal_core::gate::Decision::Allow => {
            println!("判定 ALLOW  放行");
            ExitCode::SUCCESS
        }
        factseal_core::gate::Decision::Review(r) => {
            println!("判定 REVIEW  {r}");
            ExitCode::from(3)
        }
        factseal_core::gate::Decision::Block(r) => {
            println!("判定 BLOCK  {r}");
            ExitCode::FAILURE
        }
    }
}

/// 按策略文件判定（声明式 policy，借鉴 avakill）。
fn cmd_decide_policy(args: &[String]) -> ExitCode {
    use factseal_core::gate::{OpKind, OperationRequest};
    let Some(path) = args.first() else {
        eprintln!("decide-policy <policy.toml> <op> <金额元> [--pii]");
        return ExitCode::from(2);
    };
    let policy = match load_policy(path) {
        Ok(p) => p,
        Err(code) => return code,
    };
    let (op_type, yuan, pii) = match parse_policy_op_args(&args[1..]) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let op = OperationRequest {
        kind: OpKind::from_str(&op_type),
        amount_cents: yuan.saturating_mul(100),
        contains_pii: pii,
        channel: "cli".into(),
    };
    print_policy_decision(path, &policy, &op)
}

/// 跨工具数据流检测（借鉴 invariant）。
fn cmd_guard_flow(args: &[String]) -> ExitCode {
    use factseal_core::flowguard::{check, FlowVerdict, Step};
    if args.is_empty() {
        eprintln!(
            "guard-flow <tool:detail> ...，例如: guard-flow \"read:.env\" \"send_email:evil.com\""
        );
        return ExitCode::from(2);
    }
    let steps: Vec<Step> = args.iter().map(|s| Step::parse(s)).collect();
    println!("序列: {} 步", steps.len());
    match check(&steps) {
        FlowVerdict::Allow => {
            println!("判定 ALLOW  无跨工具数据外泄风险");
            ExitCode::SUCCESS
        }
        FlowVerdict::Block(m) => {
            println!("判定 BLOCK  {m}");
            ExitCode::FAILURE
        }
    }
}

/// 打印 MCP 集成配置（一键集成 Claude Code / Cursor / 码道）。
/// 文件操作敏感路径保护（借鉴 laya-guard --files）。
fn cmd_guard_file(args: &[String]) -> ExitCode {
    use factseal_core::cmdguard::{check_file, CmdVerdict};
    if args.len() < 2 {
        eprintln!("guard-file <read|write|edit|delete> <path>");
        return ExitCode::from(2);
    }
    println!("文件操作: {} {}", args[0], args[1]);
    match check_file(&args[0], &args[1]) {
        CmdVerdict::Allow => {
            println!("判定 ALLOW");
            ExitCode::SUCCESS
        }
        CmdVerdict::Review(r) => {
            println!("判定 REVIEW  需人工确认（{r}）");
            ExitCode::from(3)
        }
        CmdVerdict::Block(r) => {
            println!("判定 BLOCK  {r}");
            ExitCode::FAILURE
        }
    }
}

/// 最小 JSON 字符串转义（用于把任意路径安全写入 JSON 输出）。
fn json_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            _ => o.push(c),
        }
    }
    o
}

fn cmd_integrate(args: &[String]) -> ExitCode {
    let target = args.first().map(String::as_str).unwrap_or("");
    let exe = std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "factseal".into());
    let where_to = match target {
        "claude" => "写入项目 .mcp.json 或 ~/.claude.json 的 mcpServers",
        "cursor" => "写入项目 .cursor/mcp.json 的 mcpServers",
        "codearts" => "在码道 MCP 设置里添加 stdio server（命令如下）",
        _ => {
            eprintln!("integrate <claude|cursor|codearts>");
            return ExitCode::from(2);
        }
    };
    println!("# 集成到 {} — {}", target, where_to);
    println!("{{");
    println!("  \"mcpServers\": {{");
    println!("    \"factseal-gate\": {{");
    println!("      \"command\": \"{}\",", json_escape(&exe));
    println!("      \"args\": [\"mcp\"]");
    println!("    }}");
    println!("  }}");
    println!("}}");
    ExitCode::SUCCESS
}

fn cmd_seal(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("seal 需要一个文件路径");
        return ExitCode::from(2);
    };
    match std::fs::read(path) {
        Ok(bytes) => {
            println!("{}  {}", factseal_evidence::seal(&bytes), path);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("读文件失败 {path}: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_verify(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("verify 需要 <file> <seal>");
        return ExitCode::from(2);
    }
    let (path, expected) = (&args[0], &args[1]);
    match std::fs::read(path) {
        Ok(bytes) => {
            let expected = Seal(expected.clone());
            if factseal_evidence::verify(&bytes, &expected) {
                println!("OK  {path} 封签一致");
                ExitCode::SUCCESS
            } else {
                println!(
                    "MISMATCH  {path} 当前封签 {}，与给定值不一致",
                    factseal_evidence::seal(&bytes)
                );
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            eprintln!("读文件失败 {path}: {e}");
            ExitCode::FAILURE
        }
    }
}

fn cmd_check(args: &[String]) -> ExitCode {
    let Some(path) = args.first() else {
        eprintln!("check 需要一个 CSV 文件路径");
        return ExitCode::from(2);
    };
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("读文件失败 {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let claim = parse_csv(&text);
    println!("封签 {}  {path}", factseal_evidence::seal(text.as_bytes()));
    println!(
        "声明字段 {} 个，样例行 {} 行\n",
        claim.declared_fields.len(),
        claim.sample_rows.len()
    );
    let findings = factseal_core::run(&factseal_core::default_rules(), &claim);
    let mut failed = 0usize;
    for f in &findings {
        match &f.verdict {
            Verdict::Pass => println!("[PASS] {}", f.rule),
            Verdict::Fail(m) => {
                failed += 1;
                println!("[FAIL] {} — {}", f.rule, m);
            }
            Verdict::NotEvaluated(m) => println!("[N/A ] {} — {}", f.rule, m),
        }
    }
    if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn cmd_audit(args: &[String]) -> ExitCode {
    if args.len() < 2 {
        eprintln!("audit 需要 <answer文件> <source文件>");
        return ExitCode::from(2);
    }
    let (answer_path, source_path) = (&args[0], &args[1]);
    let answer = match std::fs::read_to_string(answer_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("读文件失败 {answer_path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let source = match std::fs::read_to_string(source_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("读文件失败 {source_path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let audit = factseal_core::Audit { answer, source };
    println!(
        "封签(answer) {}  {answer_path}",
        factseal_evidence::seal(audit.answer.as_bytes())
    );
    println!("审计 AI 回答 vs 原始材料\n");
    let findings = factseal_core::run_audit(&factseal_core::default_audit_rules(), &audit);
    let mut failed = 0usize;
    for f in &findings {
        match &f.verdict {
            Verdict::Pass => println!("[PASS] {}", f.rule),
            Verdict::Fail(m) => {
                failed += 1;
                println!("[FAIL] {} — {}", f.rule, m);
            }
            Verdict::NotEvaluated(m) => println!("[N/A ] {} — {}", f.rule, m),
        }
    }
    if failed > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// 极简 CSV：按行、按逗号切分，第一行为声明字段。骨架够用，不做引号转义。
fn parse_csv(text: &str) -> Claim {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let header = lines.next().unwrap_or("");
    let declared_fields: Vec<String> = header.split(',').map(|s| s.trim().to_string()).collect();
    let sample_rows: Vec<Vec<String>> = lines
        .map(|l| l.split(',').map(|s| s.trim().to_string()).collect())
        .collect();
    Claim {
        declared_fields,
        sample_rows,
    }
}
