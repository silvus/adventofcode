// https://adventofcode.com/2025/day/7

// static FILE_INPUT: &'static str = include_str!("../input_7.txt");
static FILE_INPUT: &'static str = include_str!("../input_7_exemple.txt");

pub fn solve() {
    let lines = FILE_INPUT.lines();

    // let start = lines.first().unwrap().chars();

    // let start = lines
    //     .first()
    //     .unwrap()
    //     .chars()
    //     .position(|c| c == 'S')
    //     .unwrap();
    // let start = lines.

    let mut starting_position = 0;
    let mut beam: Vec<Vec<usize>> = Vec::new();
    beam.resize_with(1, Vec::new);

    // log::info!("Total count: {total}");
    for (l_index, line) in lines.enumerate() {
        let c = line.chars();

        if l_index == 0 {
            starting_position = line.chars().position(|c| c == 'S').unwrap();
            log::info!("Starting position: {:?}", starting_position);

            beam[0].push(starting_position);
        } else {
            for (c_index, character) in c.enumerate() {
                if character == '^' {
                    if beam.len() <= l_index {
                        beam.resize_with(l_index + 1, Vec::new);
                    }

                    // beam[l_index].push(c_index - 1 c_index + 1]);

                    // Push only if not present
                    let previous = c_index - 1;
                    if !beam[l_index].contains(&previous) {
                        beam[l_index].push(previous);
                    }
                    let next = c_index + 1;
                    if !beam[l_index].contains(&next) {
                        beam[l_index].push(next);
                    }
                    // log::debug!("split");
                    // TODO push only on new line
                    // beam.set(c_index, vec![c_index - 1, c_index + 1]);

                    // if beam.get(l_index) {

                    // beam.push(vec![c_index - 1, c_index + 1]);
                    // }    else {
                    // }
                }
            }
        }

        println!("{}", line);
    }

    // println!(beam.len());
    for b in beam {
        println!("{:?}", b);
    }
}
