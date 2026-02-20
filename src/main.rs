use proconio::{input_interactive};
use rand::{SeedableRng, Rng};
use rand::seq::SliceRandom;
use rand::rngs::StdRng;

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
        for (i, &(sx, sy)) in s.iter().enumerate() {
            owners[sx][sy] = i as isize;
            levels[sx][sy] = 1;
        }

        Self { n, m, max_turn: t, max_level: u, players: s, values: v, owners, levels }
    }

    fn action(&mut self, x: usize, y: usize) {
        let n = self.n;
        let m = self.m;

        println!("{} {}", x, y);

        input_interactive! {
            t: [(usize, usize); m],
            e: [(usize, usize); m],
            o: [[isize; n]; n],
            l: [[usize; n]; n],
        }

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
        let (sx, sy) = self.judge.players[0];
        for _ in 0..self.judge.max_turn {
            self.judge.action(sx, sy);
        }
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
