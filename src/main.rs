use proconio::{input_interactive};
use std::collections::{HashSet, VecDeque};
use rand::{SeedableRng, Rng};
use rand::seq::SliceRandom;
use rand::rngs::StdRng;
use std::time::Instant;

const DIRS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

fn is_safe(p: usize, i: usize, j: usize, owners: &Vec<Vec<isize>>) -> bool {
    if p as isize != owners[i][j] && owners[i][j] != -1 { return false; }

    let n = owners.len();

    let mut safe = true;
    for (di, dj) in DIRS {
        let i2 = i as isize + di;
        let j2 = j as isize + dj;
        if i2 < 0 || i2 >= n as isize || j2 < 0 || j2 >= n as isize { continue; }
        let i2 = i2 as usize;
        let j2 = j2 as usize;

        let owner = owners[i2][j2];
        if owner != p as isize && owner != -1 {
            safe = false;
        }
    }

    safe
}

fn legal_actions(player: usize, players: &Vec<(usize, usize)>, owners: &Vec<Vec<isize>>, values: &Vec<Vec<usize>>, levels: &Vec<Vec<usize>>, max_level: usize) -> Vec<(usize, usize)> {
    let n = owners.len();
    let (si, sj) = players[player];
    let mut legal_actions: HashSet<(usize, usize)> = HashSet::new();
    legal_actions.insert((si, sj));
    let mut que: VecDeque<(usize, usize)> = VecDeque::new();
    let mut visited: Vec<Vec<bool>> = vec![vec![false; n]; n];
    que.push_front((si, sj));
    visited[si][sj] = true;

    while let Some((i, j)) = que.pop_back() {
        for (di, dj) in DIRS {
            let i2 = i as isize + di;
            let j2 = j as isize + dj;
            if i2 < 0 || i2 >= n as isize || j2 < 0 || j2 >= n as isize { continue; }
            let i2 = i2 as usize;
            let j2 = j2 as usize;

            if visited[i2][j2] { continue; }
            visited[i2][j2] = true;
            let owner = owners[i2][j2];
            if owner == player as isize {
                legal_actions.insert((i2, j2));
                que.push_front((i2, j2));
            } else if owner == -1 {
                legal_actions.insert((i2, j2));
            } else {
                if players[owner as usize] != (i2, j2) {
                    legal_actions.insert((i2, j2));
                }
            }
        }
    }

    // 攻撃されない領土は価値が一番高い領土の行動のみ残す
    let legal_actions: Vec<(usize, usize)> = legal_actions.into_iter().collect();
    let mut legal_actions2: Vec<(usize, usize)> = Vec::new();
    let (mut opt_i, mut opt_j) = legal_actions[0]; 
    let mut opt_value = 0;
    for &(i, j) in legal_actions.iter() {
        if is_safe(player, i, j, owners) {
            let value = values[i][j];
            if value > opt_value && levels[i][j] < max_level {
                opt_value = value;
                (opt_i, opt_j) = (i, j);
            }
        } else {
            legal_actions2.push((i, j));
        }
    }
    legal_actions2.push((opt_i, opt_j));

    legal_actions
    // legal_actions2
}

#[derive(Clone)]
struct State {
    max_turn: usize,
    max_level: usize,
    values: Vec<Vec<usize>>,
    players: Vec<(usize, usize)>,
    owners: Vec<Vec<isize>>,
    levels: Vec<Vec<usize>>,
    turn: usize,
    all_legal_actions: Vec<Vec<(usize, usize)>>,
}

impl State {
    fn advance(&mut self, next_actions: &Vec<(usize, usize)>) {
        let m = self.players.len();

        // 移動先決定
        let mut success: Vec<bool> = vec![true; m];
        for p1 in 0..m {
            let now = self.players[p1];
            let mut cand = next_actions[p1];
            for p2 in 0..m {
                if p1 == p2 { continue; }
                // 移動先が同じで自分の領土でなければ元に戻す
                if cand == next_actions[p2] && self.owners[cand.0][cand.1] != p1 as isize {
                    cand = now;
                    success[p1] = false;
                    break;
                }
            }
            self.players[p1] = cand;
        }

        // 領土の更新
        let mut need_to_update_legal_actions = false;
        for p in 0..m {
            if !success[p] { continue; }
            let (i2, j2) = self.players[p];
            let owner = self.owners[i2][j2];
            let level = self.levels[i2][j2];
            match owner {
                -1 => {
                    self.owners[i2][j2] = p as isize;
                    self.levels[i2][j2] = 1;
                    need_to_update_legal_actions = true;
                },
                p => {
                    self.levels[i2][j2] = (level+1).min(self.max_level);
                },
                _ => {
                    self.levels[i2][j2] -= 1;
                    if self.levels[i2][j2] == 0 {
                        self.owners[i2][j2] = p as isize;
                        self.levels[i2][j2] = 1;
                        need_to_update_legal_actions = true;
                    }
                }
            }
        }

        if need_to_update_legal_actions {
            for p in 0..m {
                self.all_legal_actions[p] = legal_actions(p, &self.players, &self.owners, &self.values, &self.levels, self.max_level);
            }
        }
    }

    fn playout(&mut self, rng: &mut StdRng, now_turn: usize) -> usize {
        let m = self.players.len();

        // 全員の行動をランダムに決める
        let mut next_actions: Vec<(usize, usize)> = Vec::new();
        for p in 0..m {
            let k = rng.gen_range(0..self.all_legal_actions[p].len());
            next_actions.push(self.all_legal_actions[p][k]);
        }

        // 行動反映
        self.advance(&next_actions);
        self.turn += 1;

        if self.turn == self.max_turn || now_turn+3 == self.turn {
            self.score()
        } else {
            self.playout(rng, now_turn)
        }
    }

    fn score(&self) -> usize {
        let n = self.owners.len();
        let m = self.players.len();
        let mut scores: Vec<usize> = vec![0; m];
        for i in 0..n {
            for j in 0..n {
                let owner = self.owners[i][j];
                let level = self.levels[i][j];
                if owner == -1 { continue; }
                scores[owner as usize] += self.values[i][j] * level;
            }
        }

        let my_score = scores[0];
        let op_score = *scores[1..m].iter().max().unwrap();
        let score = (100_000.0 * (1.0 + my_score as f64 / op_score as f64).log2()).round() as usize;

        score
    }
}

struct Judge {
    n: usize,
    m: usize,
    max_turn: usize,
    max_level: usize,
    values: Vec<Vec<usize>>,
    players: Vec<(usize, usize)>,
    owners: Vec<Vec<isize>>,
    levels: Vec<Vec<usize>>,
    turn: usize,
    w: Vec<(f64, f64, f64, f64, f64)>,
    r: Vec<(f64, f64)>,
}

impl Judge {
    fn new() -> Self {
        input_interactive! {
            n: usize,
            m: usize,
            t: usize,
            u: usize,
            v: [[usize; n]; n],
            s: [(usize, usize); m],
        }

        let mut owners: Vec<Vec<isize>> = vec![vec![-1; n]; n];
        let mut levels: Vec<Vec<usize>> = vec![vec![0; n]; n];
        for (p, &(si, sj)) in s.iter().enumerate() {
            owners[si][sj] = p as isize;
            levels[si][sj] = 1;
        }

        // デバッグ時(ローカル実行時)
        let (w, r) = if cfg!(debug_assertions) {
            input_interactive! {
                w: [(f64, f64, f64, f64, f64); m-1],
                r: [(f64, f64); (m-1)*t],
            }
            (w, r)
        } else {
            let (w, r) = (vec![(0.0, 0.0, 0.0, 0.0, 1.0); m-1], vec![(0.0, 0.0); u*(m-1)]);
            (w, r)
        };

        Self { n, m, max_turn: t, max_level: u, players: s, values: v, owners, levels, turn: 0, w, r }
    }

    fn get_state(&self) -> State {
        let max_turn = self.max_turn;
        let max_level = self.max_level;
        let values = self.values.clone();
        let players = self.players.clone();
        let owners = self.owners.clone();
        let levels = self.levels.clone();
        let turn = self.turn;
        let mut all_legal_actions: Vec<Vec<(usize, usize)>> = Vec::new();
        for p in 0..self.m {
            all_legal_actions.push(legal_actions(p, &self.players, &self.owners, &self.values, &self.levels, self.max_level));
        }

        State { max_turn, max_level, values, players, owners, levels, turn, all_legal_actions }
    }

    fn action(&mut self, i: usize, j: usize) {
        let n = self.n;
        let m = self.m;

        println!("{} {}", i, j);

        let (t, e, o, l) = if cfg!(debug_assertions) {
            // デバッグ時(ローカル実行時)
            let mut t: Vec<(usize, usize)> = vec![(i, j)];
            let mut e: Vec<(usize, usize)> = Vec::new();
            let mut owners: Vec<Vec<isize>> = self.owners.clone();
            let mut levels: Vec<Vec<usize>> = self.levels.clone();

            // 敵の行動決定
            for p in 1..m {
                t.push(self.enemy_action(p));
            }
            
            // 移動先決定
            let mut success: Vec<bool> = vec![true; m];
            for p1 in 0..m {
                let now = self.players[p1];
                let mut cand = t[p1];
                for p2 in 0..m {
                    if p1 == p2 { continue; }
                    if t[p1] == t[p2] && self.owners[cand.0][cand.1] != p1 as isize {
                        cand = now;
                        success[p1] = false;
                        break;
                    }
                }
                e.push(cand);
            }

            // 領土の更新
            for p in 0..m {
                if !success[p] { continue; }
                let (i2, j2) = e[p];
                let owner = owners[i2][j2];
                let level = levels[i2][j2];
                match owner {
                    -1 => {
                        owners[i2][j2] = p as isize;
                        levels[i2][j2] = 1;
                    },
                    p => {
                        levels[i2][j2] = (level+1).min(self.max_level);
                    },
                    _ => {
                        levels[i2][j2] -= 1;
                        if levels[i2][j2] == 0 {
                            owners[i2][j2] = p as isize;
                            levels[i2][j2] = 1;
                        }
                    }
                }
            }
            
            (t, e, owners, levels)
        } else {
            input_interactive! {
                t: [(usize, usize); m],
                e: [(usize, usize); m],
                o: [[isize; n]; n],
                l: [[usize; n]; n],
            }

            (t, e, o, l)
        };

        self.turn += 1;
        self.players = e;
        self.owners = o;  // 差分更新できる
        self.levels = l;  // 差分更新できる
        // eprintln!("players: {:?}", self.players);
    }

    // デバッグ時(ローカル実行)のみ
    fn enemy_action(&self, p: usize) -> (usize, usize) {
        let (wa, wb, wc, wd, e) = self.w[p-1];
        let (r1, r2) = self.r[self.turn*(p-1)];

        let legal_actions = legal_actions(p, &self.players, &self.owners, &self.values, &self.levels, self.max_level);

        let (i, j) = if e > r1 {
            // ランダム
            let interval = 1.0 / legal_actions.len() as f64;
            let k = (r2 / interval).floor() as usize;

            legal_actions[k]
        } else {
            // 貪欲
            let mut opt_eval = 0.0;
            let mut opt_k = 0;
            for (k, &(i2, j2)) in legal_actions.iter().enumerate() {
                let owner = self.owners[i2][j2];
                let level = self.levels[i2][j2];
                let value = self.values[i2][j2] as f64;
                
                let eval = match owner {
                    -1 => {
                        value * wa
                    },
                    p => {
                        if level < self.max_level {
                            value * wb
                        } else {
                            0.0
                        }
                    },
                    _ => {
                        if level == 1 {
                            value * wc
                        } else {
                            value * wd
                        }
                    }
                };

                if eval > opt_eval {  // evalが同じ場合の処理が必要
                    opt_eval = eval;
                    opt_k = k
                }
            }

            legal_actions[opt_k]
        };

        (i, j)
    }

    fn score(&self) -> usize {
        let m = self.m;
        let scores = self.scores();

        let my_score = scores[0];
        let op_score = *scores[1..m].iter().max().unwrap();
        let score = (100_000.0 * (1.0 + my_score as f64 / op_score as f64).log2()).round() as usize;

        score
    }

    fn scores(&self) -> Vec<usize> {
        let n = self.n;
        let m = self.m;
        let mut scores: Vec<usize> = vec![0; m];
        for i in 0..n {
            for j in 0..n {
                let owner = self.owners[i][j];
                let level = self.levels[i][j];
                if owner == -1 { continue; }
                scores[owner as usize] += self.values[i][j] * level;
            }
        }

        scores
    }
}

struct Solver {
    judge: Judge,
    rng: StdRng,
    start: Instant,
}

impl Solver {
    fn new(judge: Judge, seed: u64, start: Instant) -> Self {
        let rng = StdRng::seed_from_u64(seed);

        Self { judge, rng, start }
    }

    fn solve(&mut self) {
        for t in 0..self.judge.max_turn {
            let mut all_legal_actions: Vec<Vec<(usize, usize)>> = Vec::new();
            for p in 0..self.judge.m {
                all_legal_actions.push(legal_actions(p, &self.judge.players, &self.judge.owners, &self.judge.values, &self.judge.levels, self.judge.max_level));
            }
            // let k = self.greedy_action(0, &all_legal_actions[0]);
            // let (i, j) = all_legal_actions[0][k];
            let limit_ms = self.time_for_this_turn();
            let (i, j) = self.montecarlo(limit_ms);
            self.judge.action(i, j);
            // eprintln!("turn: {}, score: {}", self.judge.turn, self.judge.score());
            // eprintln!("players: {:?}", self.judge.players);
            // if t > 2 { break; }
        }
    }

    fn time_for_this_turn(&self) -> u128 {
        let total_limit = 19000_u128; // ms
        let elapsed = self.start.elapsed().as_millis();

        let remaining = total_limit.saturating_sub(elapsed);
        let turns_left = self.judge.max_turn - self.judge.turn;

        // このターンに使える時間
        remaining / turns_left as u128
    }

    fn montecarlo(&mut self, limit_ms: u128) -> (usize, usize) {
        let turn_start = Instant::now();
        let m = self.judge.m;

        let state = self.judge.get_state();
        let mut all_legal_actions: Vec<Vec<(usize, usize)>> = Vec::new();
        for p in 0..m {
            all_legal_actions.push(legal_actions(p, &self.judge.players, &self.judge.owners, &self.judge.values, &self.judge.levels, self.judge.max_level));
        }
        let action_cnt = all_legal_actions[0].len();
        let mut scores: Vec<usize> = vec![0; action_cnt];
        let mut cnts: Vec<usize> = vec![0; action_cnt];
        let mut cnt = 0;
        
        while turn_start.elapsed().as_millis() < limit_ms {
            let mut next_state = state.clone();
            let mut next_actions: Vec<(usize, usize)> = Vec::new();

            // 自分の行動は順に試す
            let k = cnt % action_cnt;
            next_actions.push(all_legal_actions[0][k]);

            // 他のプライヤーの行動はランダムと貪欲
            let eps = 0.3;
            for p in 1..m {
                let k = if self.rng.r#gen::<f64>() < eps {
                    self.rng.gen_range(0..all_legal_actions[p].len())
                } else {
                    self.greedy_action(p, &all_legal_actions[p])
                };
                next_actions.push(all_legal_actions[p][k]);
            }

            // 次の行動を反映
            next_state.advance(&next_actions);

            // プレイアウト
            let score = next_state.playout(&mut self.rng, self.judge.turn);

            // 結果を反映
            scores[k] += score;
            cnts[k] += 1;

            cnt += 1;
        }
        eprintln!("turn: {}, montecarlo: {}, limit_ms: {}", self.judge.turn+1, cnt, limit_ms);

        let mut opt_k = 0;
        let mut opt_eval = f64::MIN;
        for k in 0..action_cnt {
            let eval = scores[k] as f64 / cnts[k] as f64;
            if eval > opt_eval {
                opt_eval = eval;
                opt_k = k;
            }
        }

        // eprintln!("turn: {}, legal_actions: {}, opt_eval: {}, montecarlo: {}, limit_ms: {}, opt_action: {:?}", self.judge.turn, all_legal_actions[0].len(), opt_eval, cnt, limit_ms, all_legal_actions[0][opt_k]);
        all_legal_actions[0][opt_k]
    }

    fn next_dirs(&self, i: usize, j: usize) -> Vec<(usize, usize)> {
        let n = self.judge.n;

        let mut next_dirs: Vec<(usize, usize)> = Vec::new();
        for (di, dj) in DIRS {
            let i2 = i as isize + di;
            let j2 = j as isize + dj;
            if i2 < 0 || i2 >= n as isize || j2 < 0 || j2 >= n as isize { continue; }
            let i2 = i2 as usize;
            let j2 = j2 as usize;
            next_dirs.push((i2, j2));
        }

        next_dirs
    }

    fn greedy_action(&self, p: usize, legal_actions: &Vec<(usize, usize)>) -> usize {
        let m = self.judge.m;
        let mut opt_eval = f64::MIN;
        let mut opt_k = 0;
        let scores = self.judge.scores();
        for (k, &(i, j)) in legal_actions.iter().enumerate() {
            let updated_scores = self.simulate(p, i, j, &scores);
            // 二手行動
            // let mut base_scores: Vec<usize> = vec![0; m];
            // for &(i2, j2) in self.next_dirs(i, j).iter() {
            //     let next_scores = self.simulate(p, i2, j2, &updated_scores);
            //     for (p2, &s) in next_scores.iter().enumerate() {
            //         base_scores[p2] += s;
            //     }
            // }

            let eval = self.calc_score(&updated_scores);
            if eval > opt_eval {
                opt_eval = eval;
                opt_k = k;
            }
        }

        opt_k
    }

    fn territory(&self, player: usize) -> Vec<(usize, usize)> {
        let n = self.judge.n;
        let (si, sj) = self.judge.players[player];
        let mut territory: Vec<(usize, usize)> = vec![(si, sj)];
        let mut que: VecDeque<(usize, usize)> = VecDeque::new();
        let mut visited: Vec<Vec<bool>> = vec![vec![false; n]; n];
        que.push_front((si, sj));
        visited[si][sj] = true;

        while let Some((i, j)) = que.pop_back() {
            for (di, dj) in DIRS {
                let i2 = i as isize + di;
                let j2 = j as isize + dj;
                if i2 < 0 || i2 >= n as isize || j2 < 0 || j2 >= n as isize { continue; }
                let i2 = i2 as usize;
                let j2 = j2 as usize;

                if visited[i2][j2] || self.judge.owners[i2][j2] != player as isize { continue; }
                territory.push((i2, j2));
                que.push_front((i2, j2));
                visited[i2][j2] = true;
            }
        }

        territory
    }

    fn exist_player(&self, i: usize, j: usize) -> isize {
        let mut exist_player = -1;
        for (p, &(pi, pj)) in self.judge.players.iter().enumerate().skip(1) {
            if (pi, pj) == (i, j) {
                exist_player = p as isize;
            }
        }

        exist_player
    }

    fn candidate_actions(&self, player: usize) -> Vec<(usize, usize)> {
        let n = self.judge.n;

        // 現在の位置から到達可能領土を算出
        let territory = self.territory(player);

        let mut actions: HashSet<(usize, usize)> = HashSet::new();
        for &(i, j) in territory.iter() {
            actions.insert((i, j));
            for (di, dj) in DIRS {
                let i2 = i as isize + di;
                let j2 = j as isize + dj;
                if i2 < 0 || i2 >= n as isize || j2 < 0 || j2 >= n as isize { continue; }
                let i2 = i2 as usize;
                let j2 = j2 as usize;

                let exist_player = self.exist_player(i2, j2);
                if exist_player > 0 { continue; }

                actions.insert((i2, j2));
            }
        }

        actions.into_iter().collect::<Vec<(usize, usize)>>()
    }

    fn simulate(&self, p: usize, i: usize, j: usize, scores: &Vec<usize>) -> Vec<usize> {
        let level = self.judge.levels[i][j];
        let owner = self.judge.owners[i][j];
        let value = self.judge.values[i][j];
        let mut scores = scores.clone();

        if owner == p as isize {
            if level < self.judge.max_level {
                scores[0] += value;
            }
        } else if owner == -1 {
            scores[0] += value
        } else {
            scores[owner as usize] -= value;
            if level == 1 {
                scores[0] += value;
            }
        };

        scores
    }

    fn calc_score(&self, scores: &Vec<usize>) -> f64 {
        let s0 = scores[0] as f64;
        let mut sa = 0;
        for &s in scores.iter().skip(1) {
            sa = sa.max(s);
        }
        let eval = s0 / sa as f64;

        eval
    }

    fn result(&self) {
        eprintln!("{{ \"score\": {} }}", self.judge.score());
    }
}

fn main() {
    let start = Instant::now();
    let judge = Judge::new();
    let mut solver = Solver::new(judge, 0, start);

    solver.solve();

    solver.result();
}
