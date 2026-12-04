use aoc26::bench;

fn main() {
    bench("p1", part1, include_str!("../../inputs/d4.txt").trim());
    bench("p2", part2, include_str!("../../inputs/d4.txt").trim());
}

fn part1(input: &str) -> i64 {
    let mut first_chunk = Vec::new();
    let mut total = 0;

    for barcode_str in input.lines() {
        let barcode = barcode_str.as_bytes();

        for i in 1..=barcode.len() {
            let mut chunks = barcode.chunks(i);
            first_chunk.clear();
            first_chunk.extend_from_slice(chunks.next().unwrap());

            let every_chunk_matches = chunks.all(|chunk| {
                for (c1, c2) in first_chunk.iter_mut().zip(chunk.iter().copied()) {
                    match (*c1, c2) {
                        (b'?', c2) => *c1 = c2,
                        (_, b'?') => {}
                        (c1, c2) => {
                            if c1 != c2 {
                                return false;
                            }
                        }
                    }
                }
                true
            });

            if every_chunk_matches {
                total += i64::try_from(i).unwrap();
                break;
            }
        }
    }

    total
}

fn part2(input: &str) -> i64 {
    // lazy
    part1(&input.replace('\n', ""))
}
