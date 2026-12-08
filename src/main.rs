// https://github.com/maiks1989/AtcoderRust

use proconio::input;
use std::collections::VecDeque;

fn main() {
    input! {
        n: usize,
        a: [[usize;n];n]
    }
    let dist = grid_bfs(&a, 0usize, 0usize);
    let ans = &dist[n - 1][n - 1];
    if ans == &usize::MAX {
        println!("-1");
    } else {
        println!("{}", ans + 1);
    }
}

fn grid_bfs(grid: &[Vec<usize>], sy: usize, sx: usize) -> Vec<Vec<usize>> {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![usize::MAX; w]; h];
    let mut q = VecDeque::new();
    dist[sy][sx] = 0usize;
    q.push_back((sy, sx));
    let dirs = [(0, 1), (1, 0), (0, !0), (!0, 0)];
    while let Some((y, x)) = q.pop_front() {
        for &(dy, dx) in &dirs {
            let ny = y.wrapping_add(dy);
            let nx = x.wrapping_add(dx);
            if !((ny < h) && (nx < w)) {
                continue;
            }

            let ok = if (x + y) % 2 == 0 {
                grid[ny][nx] < grid[y][x]
            } else {
                grid[ny][nx] > grid[y][x]
            };

            if !ok {
                continue;
            }

            if dist[ny][nx] == usize::MAX {
                dist[ny][nx] = dist[y][x] + 1;
                q.push_back((ny, nx));
            }
        }
    }
    dist
}
