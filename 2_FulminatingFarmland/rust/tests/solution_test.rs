use rstest::rstest;
use rust::Solution;

#[rstest]
#[case("obbvb", 16)]
#[case("roygbv", 11)]
#[case("vbgyor", 30)]
#[case("vvvvvv", 35)]
fn basic_travel_distance(#[case] program: &str, #[case] expected: i32) {
    let actual = Solution::travel_distance(program.to_owned());

    assert_eq!(actual, expected);
}

#[test]
fn input_travel_distance() {
    let program = include_str!("input.txt").trim();

    let actual = Solution::travel_distance(program.to_owned());

    assert_eq!(actual, 3492);
}

#[rstest]
#[case("vrvbvg", 33)]
#[case("groovyyoyo", 55)]
#[case("roygbvroygbvroygbv", 103)]
fn basic_rearranged_travel_distance(#[case] program: &str, #[case] expected: i32) {
    assert_eq!(
        Solution::rearranged_travel_distance(program.to_owned()),
        expected
    );
}

#[test]
fn input_rearranged_travel_distance() {
    let program = include_str!("input.txt").trim();
    assert_eq!(
        Solution::rearranged_travel_distance(program.to_owned()),
        5749
    );
}
