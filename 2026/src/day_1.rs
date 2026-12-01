// https://adventofcode.com/2026/day/1

use std::collections::HashMap;

static FILE_INPUT: &'static str = include_str!("../input_1.txt");

pub fn solve() {
    let file_lines_count = FILE_INPUT.lines().count();

    log::info!("Reading input - Iterating on {file_lines_count} ids");

    let mut ids = HashMap::new();

    for line in FILE_INPUT.lines() {
        let id = line.to_string();
        let stat = ids.entry(id.to_string()).or_insert(0);
        *stat += 1;
    }

    let mut solution_max: i32 = 1;

    for _i in 0..3 {
        let (top_id, _count) = {
            ids.iter()
                .max_by(|a, b| a.1.cmp(b.1))
                .map(|(id, count)| (id.clone(), *count))
                .unwrap()
        };

        ids.remove(&top_id);

        log::info!("Most frequent ids: {}", top_id);
        solution_max = solution_max * top_id.parse::<i32>().unwrap();
    }
    log::info!("Most frequent solution: {}", solution_max);

    let mut solution_min: i32 = 1;
    for _i in 0..3 {
        let (top_id, _count) = {
            ids.iter()
                .min_by(|a, b| a.1.cmp(b.1))
                .map(|(id, count)| (id.clone(), *count))
                .unwrap()
        };

        ids.remove(&top_id);

        log::info!("Least frequent ids: {}", top_id);
        solution_min = solution_min * top_id.parse::<i32>().unwrap();
    }
    log::info!("Least frequent solution: {}", solution_min);

    log::info!("end")
}
