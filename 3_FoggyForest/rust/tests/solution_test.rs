use rstest::rstest;
use rust::Solution;

#[rstest]
#[case::outer_corners("#...#\n.....\n.....\n.....\n#...#", 1)]
#[case::offset_square(".#..#\n.....\n.....\n.#..#\n.....", 1)]
#[case::adjacent_trees(".....\n.##..\n.##..\n.....\n.....", 1)]
#[case::irregular_forest("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
#[case::nested_squares("#..#\n.##.\n.##.\n#..#", 2)]
#[case::shared_corner("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
#[case::shifted_squares("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2)]
#[case::separate_squares(".##..\n.##.#\n.....\n#.##.\n..##.", 2)]
#[case::four_small_and_one_large("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
#[case::full_forest("#####\n#####\n#####\n#####\n#####", 30)]
#[case::single_tree("#..\n...\n...", 0)]
#[case::puzzle_input(include_str!("input.txt"), 411)]
fn count_squares(#[case] input: &str, #[case] expected: i32) {
    let map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    assert_eq!(Solution::new(map.clone()).count_squares(), expected);
    assert_eq!(Solution::new(map).faster_count_squares(), expected);
}

#[rstest]
#[case::outer_corners("#...#\n.....\n.....\n.....\n#...#", 1)]
#[case::offset_square(".#..#\n.....\n.....\n.#..#\n.....", 1)]
#[case::adjacent_trees(".....\n.##..\n.##..\n.....\n.....", 1)]
#[case::irregular_forest("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 5)]
#[case::nested_squares("#..#\n.##.\n.##.\n#..#", 2)]
#[case::shared_corner("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
#[case::shifted_squares("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 4)]
#[case::separate_squares(".##..\n.##.#\n.....\n#.##.\n..##.", 3)]
#[case::four_small_and_one_large("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 6)]
#[case::full_forest("#####\n#####\n#####\n#####\n#####", 50)]
#[case::rotated_square(".#.\n#.#\n.#.", 1)]
#[case::rectangle(".#.#.\n.....\n.....\n.....\n.#.#.", 0)]
#[case::single_tree("#..\n...\n...", 0)]
#[case::puzzle_input(include_str!("input.txt"), 2730)]
fn count_rotated_squares(#[case] input: &str, #[case] expected: i32) {
    let map: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    assert_eq!(Solution::new(map.clone()).count_rotated_squares(), expected);
    assert_eq!(Solution::new(map).faster_count_rotated_squares(), expected);
}
