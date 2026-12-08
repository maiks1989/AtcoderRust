use std::collections::VecDeque;

fn grid_bfs(grid: &[Vec<char>], sy: usize, sx: usize) -> Vec<Vec<usize>> {
    let (h, w) = (grid.len(), grid[0].len());
    let mut dist = vec![vec![usize::MAX; w]; h];
    let mut q = VecDeque::new();
    dist[sy][sx] = 0;
    q.push_back((sy, sx));
    let dirs = [(0, 1), (1, 0), (0, !0), (!0, 0)];
    while let Some((y, x)) = q.pop_front() {
        for &(dy, dx) in &dirs {
            let ny = y.wrapping_add(dy);
            let nx = x.wrapping_add(dx);
            if ny < h && nx < w && grid[ny][nx] != '#' && dist[ny][nx] == usize::MAX {
                dist[ny][nx] = dist[y][x] + 1;
                q.push_back((ny, nx));
            }
        }
    }
    dist
}
