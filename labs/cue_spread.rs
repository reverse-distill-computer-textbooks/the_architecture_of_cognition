//! Bounded, max-based spreading; a toy inspired by Anderson's ACT*.
type Graph = [[bool; 3]; 3];

fn spread(graph: &Graph, seeds: [u32; 3], steps: usize) -> [u32; 3] {
    let mut values = seeds;
    for _ in 0..steps {
        let mut following = values;
        for (u, row) in graph.iter().enumerate() {
            for (v, &edge) in row.iter().enumerate() {
                if edge {
                    following[v] = following[v].max(values[u] / 2);
                }
            }
        }
        values = following;
    }
    values
}

fn oracle(graph: &Graph, seeds: [u32; 3], steps: usize) -> [u32; 3] {
    fn visit(graph: &Graph, scores: &mut [u32; 3], u: usize, seed: u32, hops: usize, steps: usize) {
        scores[u] = scores[u].max(seed / (1 << hops));
        if hops < steps {
            for (v, &edge) in graph[u].iter().enumerate() {
                if edge {
                    visit(graph, scores, v, seed, hops + 1, steps);
                }
            }
        }
    }
    let mut scores = [0; 3];
    for (u, &seed) in seeds.iter().enumerate() {
        visit(graph, &mut scores, u, seed, 0, steps);
    }
    scores
}

fn check() {
    let mut count = 0;
    for mask in 0..512 {
        let graph = std::array::from_fn(|u| std::array::from_fn(|v| mask & (1 << (3 * u + v)) != 0));
        for seeds in [[0, 0, 0], [31, 0, 0], [0, 17, 0], [5, 0, 11]] {
            for steps in 0..4 {
                assert_eq!(spread(&graph, seeds, steps), oracle(&graph, seeds, steps));
                count += 1;
            }
        }
    }
    println!("{count} walk-oracle comparisons passed");
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--test"] {
        check();
    } else if args.is_empty() {
        let graph = [[false, true, true], [false, false, true], [false, false, false]];
        for seeds in [[48, 0, 0], [0, 48, 0]] {
            let [panel, latch, gasket] = spread(&graph, seeds, 2);
            println!("panel={panel} latch={latch} gasket={gasket}");
        }
    } else {
        eprintln!("usage: cue_spread [--test]");
        std::process::exit(2);
    }
}
