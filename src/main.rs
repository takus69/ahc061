use proconio::{input_interactive};
use std::collections::{HashSet, VecDeque};
use rand::{SeedableRng, Rng};
use rand::seq::SliceRandom;
use rand::rngs::StdRng;

const DIRS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

struct Judge {
    n: usize,
    m: usize,
    max_turn: usize,
    max_level: usize,
    values: Vec<Vec<usize>>,
    players: Vec<(usize, usize)>,
    owners: Vec<Vec<isize>>,
    levels: Vec<Vec<usize>>,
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

        Self { n, m, max_turn: t, max_level: u, players: s, values: v, owners, levels }
    }

    fn action(&mut self, i: usize, j: usize) {
        let n = self.n;
        let m = self.m;

        println!("{} {}", i, j);

        input_interactive! {
            t: [(usize, usize); m],
            e: [(usize, usize); m],
            o: [[isize; n]; n],
            l: [[usize; n]; n],
        }

        self.players = e;
        self.owners = o;  // 差分更新できる
        self.levels = l;  // 差分更新できる
    }

    fn score(&self) -> usize {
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

        let my_score = scores[0];
        let op_score = *scores[1..m].iter().max().unwrap();
        println!("scores: {:?}", scores);
        let score = (100_000.0 * (1.0 + my_score as f64 / op_score as f64).log2()).round() as usize;

        score
    }
}

struct Solver {
    judge: Judge,
    rng: StdRng,
}

impl Solver {
    fn new(judge: Judge, seed: u64) -> Self {
        let rng = StdRng::seed_from_u64(seed);

        Self { judge, rng }
    }

    fn solve(&mut self) {
        for _ in 0..self.judge.max_turn {
            let (i, j) = self.greedy_action();
            self.judge.action(i, j);
        }
    }

    fn greedy_action(&self) -> (usize, usize) {
        let candidate_actions = self.candidate_actions(0);
        let mut opt_eval = -1;
        let (mut opt_i, mut opt_j) = (0, 0);
        for &(i, j) in candidate_actions.iter() {
            let eval = self.simulate(i, j);
            if eval > opt_eval {
                opt_eval = eval;
                (opt_i, opt_j) = (i, j);
            }
        }

        (opt_i, opt_j)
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

    fn simulate(&self, i: usize, j: usize) -> isize {
        let level = self.judge.levels[i][j];
        let owner = self.judge.owners[i][j];
        let value = self.judge.values[i][j];

        let eval = if owner == 0 {
            if level < self.judge.max_level {
                value
            } else { 
                0
            }
        } else if owner == -1 {
            value
        } else {
            value
        };

        eval as isize
    }

    fn result(&self) {
        eprintln!("{{ \"score\": {} }}", self.judge.score());
    }
}

fn main() {
    let judge = Judge::new();
    let mut solver = Solver::new(judge, 0);

    solver.solve();

    solver.result();
}
