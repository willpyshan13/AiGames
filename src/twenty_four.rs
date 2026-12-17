use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Frac {
    pub(super) num: i64,
    pub(super) den: i64,
}

impl Frac {
    pub(super) fn from_int(n: i64) -> Self {
        Self { num: n, den: 1 }
    }

    fn normalized(mut num: i64, mut den: i64) -> Option<Self> {
        if den == 0 {
            return None;
        }
        if den < 0 {
            num = -num;
            den = -den;
        }
        let g = gcd(num.abs(), den);
        Some(Self {
            num: num / g,
            den: den / g,
        })
    }

    pub(super) fn add(self, rhs: Self) -> Option<Self> {
        let num = self.num.checked_mul(rhs.den)?.checked_add(rhs.num.checked_mul(self.den)?)?;
        let den = self.den.checked_mul(rhs.den)?;
        Self::normalized(num, den)
    }

    pub(super) fn sub(self, rhs: Self) -> Option<Self> {
        let num = self.num.checked_mul(rhs.den)?.checked_sub(rhs.num.checked_mul(self.den)?)?;
        let den = self.den.checked_mul(rhs.den)?;
        Self::normalized(num, den)
    }

    pub(super) fn mul(self, rhs: Self) -> Option<Self> {
        let num = self.num.checked_mul(rhs.num)?;
        let den = self.den.checked_mul(rhs.den)?;
        Self::normalized(num, den)
    }

    pub(super) fn div(self, rhs: Self) -> Option<Self> {
        if rhs.num == 0 {
            return None;
        }
        let num = self.num.checked_mul(rhs.den)?;
        let den = self.den.checked_mul(rhs.num)?;
        Self::normalized(num, den)
    }

    pub(super) fn is_24(self) -> bool {
        self.den == 1 && self.num == 24
    }

    pub(super) fn format_value(self) -> String {
        if self.den == 1 {
            self.num.to_string()
        } else {
            format!("{}/{}", self.num, self.den)
        }
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let r = a % b;
        a = b;
        b = r;
    }
    a.max(1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OpKind {
    Add,
    Sub,
    Mul,
    Div,
}

impl OpKind {
    pub(super) fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "−",
            Self::Mul => "×",
            Self::Div => "÷",
        }
    }

    fn precedence(self) -> u8 {
        match self {
            Self::Add | Self::Sub => 1,
            Self::Mul | Self::Div => 2,
        }
    }

    fn apply(self, a: Frac, b: Frac) -> Option<Frac> {
        match self {
            Self::Add => a.add(b),
            Self::Sub => a.sub(b),
            Self::Mul => a.mul(b),
            Self::Div => a.div(b),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExprToken {
    Card(usize),
    Op(OpKind),
    LParen,
    RParen,
}

#[derive(Clone)]
struct SolverNode {
    val: Frac,
    expr: String,
    prec: u8,
}

pub(super) fn solve_24(cards: [u8; 4]) -> Option<String> {
    let nodes: Vec<SolverNode> = cards
        .into_iter()
        .map(|n| SolverNode {
            val: Frac::from_int(i64::from(n)),
            expr: n.to_string(),
            prec: 3,
        })
        .collect();
    solve_nodes(&nodes)
}

fn solve_nodes(nodes: &[SolverNode]) -> Option<String> {
    if nodes.len() == 1 {
        return nodes[0].val.is_24().then(|| nodes[0].expr.clone());
    }
    for i in 0..nodes.len() {
        for j in 0..nodes.len() {
            if i == j {
                continue;
            }
            let a = &nodes[i];
            let b = &nodes[j];
            let mut rest = Vec::with_capacity(nodes.len() - 1);
            for (k, n) in nodes.iter().enumerate() {
                if k != i && k != j {
                    rest.push(n.clone());
                }
            }
            for op in [OpKind::Add, OpKind::Sub, OpKind::Mul, OpKind::Div] {
                if matches!(op, OpKind::Add | OpKind::Mul) && i > j {
                    continue;
                }
                let Some(val) = op.apply(a.val, b.val) else {
                    continue;
                };
                let prec = op.precedence();
                let left = if a.prec < prec {
                    format!("({})", a.expr)
                } else {
                    a.expr.clone()
                };
                let right_needs_paren =
                    b.prec < prec || (b.prec == prec && matches!(op, OpKind::Sub | OpKind::Div));
                let right = if right_needs_paren {
                    format!("({})", b.expr)
                } else {
                    b.expr.clone()
                };
                let expr = format!("{left} {} {right}", op.symbol());
                rest.push(SolverNode { val, expr, prec });
                if let Some(found) = solve_nodes(&rest) {
                    return Some(found);
                }
                rest.pop();
            }
        }
    }
    None
}

#[derive(Clone, Debug)]
pub(super) struct TwentyFourPuzzle {
    pub(super) cards: [u8; 4],
    pub(super) suits: [u8; 4],
    pub(super) tokens: Vec<ExprToken>,
    pub(super) solved: bool,
    pub(super) solution_hint: String,
}

impl TwentyFourPuzzle {
    pub(super) fn is_card_used(&self, idx: usize) -> bool {
        self.tokens.contains(&ExprToken::Card(idx))
    }

    pub(super) fn used_cards_count(&self) -> usize {
        (0..4).filter(|&i| self.is_card_used(i)).count()
    }

    pub(super) fn expr_text(&self) -> String {
        if self.tokens.is_empty() {
            return "点上方扑克牌和下方运算符拼出 24".to_owned();
        }
        self.tokens
            .iter()
            .map(|t| match t {
                ExprToken::Card(i) => self.cards[*i].to_string(),
                ExprToken::Op(op) => op.symbol().to_owned(),
                ExprToken::LParen => "(".to_owned(),
                ExprToken::RParen => ")".to_owned(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub(super) fn eval(&self) -> Option<Frac> {
        let mut pos = 0usize;
        let val = parse_expr(&self.tokens, &self.cards, &mut pos)?;
        if pos == self.tokens.len() {
            Some(val)
        } else {
            None
        }
    }
}

fn parse_expr(tokens: &[ExprToken], cards: &[u8; 4], pos: &mut usize) -> Option<Frac> {
    let mut lhs = parse_term(tokens, cards, pos)?;
    while let Some(&ExprToken::Op(op @ (OpKind::Add | OpKind::Sub))) = tokens.get(*pos) {
        *pos += 1;
        let rhs = parse_term(tokens, cards, pos)?;
        lhs = op.apply(lhs, rhs)?;
    }
    Some(lhs)
}

fn parse_term(tokens: &[ExprToken], cards: &[u8; 4], pos: &mut usize) -> Option<Frac> {
    let mut lhs = parse_factor(tokens, cards, pos)?;
    while let Some(&ExprToken::Op(op @ (OpKind::Mul | OpKind::Div))) = tokens.get(*pos) {
        *pos += 1;
        let rhs = parse_factor(tokens, cards, pos)?;
        lhs = op.apply(lhs, rhs)?;
    }
    Some(lhs)
}

fn parse_factor(tokens: &[ExprToken], cards: &[u8; 4], pos: &mut usize) -> Option<Frac> {
    match tokens.get(*pos).copied()? {
        ExprToken::Card(i) => {
            *pos += 1;
            Some(Frac::from_int(i64::from(cards[i])))
        }
        ExprToken::LParen => {
            *pos += 1;
            let inner = parse_expr(tokens, cards, pos)?;
            if tokens.get(*pos).copied() != Some(ExprToken::RParen) {
                return None;
            }
            *pos += 1;
            Some(inner)
        }
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub(super) struct TwentyFourGame {
    pub(super) puzzles: [TwentyFourPuzzle; 3],
    pub(super) active_idx: usize,
    pub(super) elapsed_secs: f32,
    pub(super) seed: u64,
    pub(super) feedback: String,
    pub(super) feedback_priority: bool,
}

impl TwentyFourGame {
    pub(super) fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let mut seed = nanos ^ 0x517C_C1B7_2722_0A95;
        if seed == 0 {
            seed = 0x1234_5678_9ABC_DEF0;
        }
        let puzzles = generate_three_puzzles(&mut seed);
        Self {
            puzzles,
            active_idx: 0,
            elapsed_secs: 0.0,
            seed,
            feedback: "一次生成 3 道题，用完 4 张牌拼出 24".to_owned(),
            feedback_priority: false,
        }
    }

    pub(super) fn new_round(&mut self) {
        self.puzzles = generate_three_puzzles(&mut self.seed);
        self.active_idx = 0;
        self.elapsed_secs = 0.0;
        self.feedback = "已生成 3 道新题！用完 4 张牌拼出 24".to_owned();
        self.feedback_priority = false;
    }

    pub(super) fn active(&self) -> &TwentyFourPuzzle {
        &self.puzzles[self.active_idx]
    }

    pub(super) fn select_puzzle(&mut self, idx: usize) {
        if idx < 3 {
            self.active_idx = idx;
            self.feedback_priority = false;
            let p = &self.puzzles[idx];
            self.feedback = if p.solved {
                format!("第 {} 题已完成！", idx + 1)
            } else {
                format!("正在挑战第 {} 题", idx + 1)
            };
        }
    }

    pub(super) fn tap_card(&mut self, card_idx: usize) {
        if card_idx >= 4 || self.puzzles[self.active_idx].solved {
            return;
        }
        let p = &mut self.puzzles[self.active_idx];
        if p.is_card_used(card_idx) {
            if p.tokens.last() == Some(&ExprToken::Card(card_idx)) {
                p.tokens.pop();
                self.refresh_eval();
                return;
            }
            self.feedback = "这张牌已经用过了".to_owned();
            self.feedback_priority = true;
            return;
        }
        if matches!(p.tokens.last(), Some(ExprToken::Card(_) | ExprToken::RParen)) {
            self.feedback = "请先选一个运算符 + − × ÷".to_owned();
            self.feedback_priority = true;
            return;
        }
        p.tokens.push(ExprToken::Card(card_idx));
        self.refresh_eval();
    }

    pub(super) fn tap_op(&mut self, op: OpKind) {
        if self.puzzles[self.active_idx].solved {
            return;
        }
        let p = &mut self.puzzles[self.active_idx];
        if let Some(ExprToken::Op(_)) = p.tokens.last() {
            if let Some(last) = p.tokens.last_mut() {
                *last = ExprToken::Op(op);
            }
            self.refresh_eval();
            return;
        }
        if !matches!(p.tokens.last(), Some(ExprToken::Card(_) | ExprToken::RParen)) {
            self.feedback = "请先选择一张扑克牌或右括号 )".to_owned();
            self.feedback_priority = true;
            return;
        }
        p.tokens.push(ExprToken::Op(op));
        self.refresh_eval();
    }

    pub(super) fn tap_paren(&mut self, open: bool) {
        if self.puzzles[self.active_idx].solved {
            return;
        }
        let p = &mut self.puzzles[self.active_idx];
        if open {
            if matches!(p.tokens.last(), Some(ExprToken::Card(_) | ExprToken::RParen)) {
                self.feedback = "左括号 ( 前面需要运算符".to_owned();
                return;
            }
            p.tokens.push(ExprToken::LParen);
        } else {
            let opens = p.tokens.iter().filter(|t| matches!(t, ExprToken::LParen)).count();
            let closes = p.tokens.iter().filter(|t| matches!(t, ExprToken::RParen)).count();
            if opens <= closes {
                self.feedback = "没有可匹配的左括号 (".to_owned();
                return;
            }
            if !matches!(p.tokens.last(), Some(ExprToken::Card(_) | ExprToken::RParen)) {
                self.feedback = "右括号 ) 前面需要数字牌".to_owned();
                return;
            }
            p.tokens.push(ExprToken::RParen);
        }
        self.refresh_eval();
    }

    pub(super) fn backspace(&mut self) {
        let p = &mut self.puzzles[self.active_idx];
        if p.solved {
            return;
        }
        p.tokens.pop();
        self.refresh_eval();
    }

    pub(super) fn clear(&mut self) {
        let p = &mut self.puzzles[self.active_idx];
        p.tokens.clear();
        p.solved = false;
        self.feedback = format!("第 {} 题已清空，重新拼算式吧", self.active_idx + 1);
        self.feedback_priority = false;
    }

    pub(super) fn hint(&mut self) {
        let hint = self.puzzles[self.active_idx].solution_hint.clone();
        self.feedback = format!("参考解法：{}", hint);
        self.feedback_priority = true;
    }

    pub(super) fn next_or_new_round(&mut self) {
        if self.all_solved() {
            self.new_round();
            return;
        }
        for offset in 1..=3 {
            let next = (self.active_idx + offset) % 3;
            if !self.puzzles[next].solved {
                self.select_puzzle(next);
                return;
            }
        }
    }

    fn refresh_eval(&mut self) {
        self.feedback_priority = false;
        let idx = self.active_idx;
        let p = &mut self.puzzles[idx];
        if let Some(val) = p.eval() {
            if p.used_cards_count() == 4 && val.is_24() {
                p.solved = true;
                if self.all_solved() {
                    self.feedback = format!("太棒了！本轮 3 题全部通关（用时 {}）", self.clock_label());
                } else {
                    self.feedback = format!("第 {} 题凑出 24 ✓ 点「下一题」继续", idx + 1);
                }
                return;
            }
            if p.used_cards_count() == 4 {
                self.feedback = format!("当前结果是 {}，再调整一下", val.format_value());
            } else {
                self.feedback = format!("当前算式 = {}", val.format_value());
            }
        } else {
            self.feedback = format!("第 {} 题拼算式中…", idx + 1);
        }
    }

    pub(super) fn solved_count(&self) -> usize {
        self.puzzles.iter().filter(|p| p.solved).count()
    }

    pub(super) fn all_solved(&self) -> bool {
        self.solved_count() == 3
    }

    pub(super) fn clock_label(&self) -> String {
        let secs = self.elapsed_secs.floor() as u32;
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    pub(super) fn tick(&mut self, dt: f32) -> bool {
        if self.all_solved() {
            return false;
        }
        let prev = self.elapsed_secs.floor() as u32;
        self.elapsed_secs += dt;
        (self.elapsed_secs.floor() as u32) != prev
    }
}

fn next_rand(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed
}

fn generate_three_puzzles(seed: &mut u64) -> [TwentyFourPuzzle; 3] {
    let mut out = Vec::with_capacity(3);
    let mut seen = Vec::with_capacity(3);
    while out.len() < 3 {
        let mut cards = [0u8; 4];
        for c in &mut cards {
            *c = ((next_rand(seed) >> 32) % 10 + 1) as u8;
        }
        let mut sorted = cards;
        sorted.sort_unstable();
        if seen.contains(&sorted) {
            continue;
        }
        let Some(solution_hint) = solve_24(cards) else {
            continue;
        };
        let mut suits = [0u8; 4];
        for (i, s) in suits.iter_mut().enumerate() {
            *s = (((next_rand(seed) >> 32) as usize + i) % 4) as u8;
        }
        seen.push(sorted);
        out.push(TwentyFourPuzzle {
            cards,
            suits,
            tokens: Vec::new(),
            solved: false,
            solution_hint,
        });
    }
    out.try_into().expect("exactly three puzzles")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_handles_fractional_solutions() {
        assert!(solve_24([3, 3, 8, 8]).is_some());
        assert!(solve_24([1, 5, 5, 5]).is_some());
        assert!(solve_24([1, 1, 1, 1]).is_none());
    }

    #[test]
    fn round_generates_three_distinct_solvable_puzzles() {
        let game = TwentyFourGame::new();
        assert_eq!(game.puzzles.len(), 3);
        let mut keys = Vec::new();
        for p in &game.puzzles {
            assert!(solve_24(p.cards).is_some());
            let mut k = p.cards;
            k.sort_unstable();
            assert!(!keys.contains(&k));
            keys.push(k);
        }
    }

    #[test]
    fn expression_evaluator_solves_fraction_24() {
        let mut g = TwentyFourGame::new();
        g.puzzles[0].cards = [3, 3, 8, 8];
        g.puzzles[0].tokens.clear();
        // 8 ÷ ( 3 − 8 ÷ 3 ) = 24
        g.tap_card(2); // 8
        g.tap_op(OpKind::Div);
        g.tap_paren(true);
        g.tap_card(0); // 3
        g.tap_op(OpKind::Sub);
        g.tap_card(3); // 8
        g.tap_op(OpKind::Div);
        g.tap_card(1); // 3
        g.tap_paren(false);
        assert!(g.puzzles[0].solved);
        assert_eq!(g.solved_count(), 1);
    }
}
