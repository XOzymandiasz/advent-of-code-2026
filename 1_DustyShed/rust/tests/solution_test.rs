use rust::Solution;

#[test]
fn basic_most_common() {
    let ids = vec![
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    assert_eq!(Solution::multiply_most_common_ids(ids), 186276);
}

#[test]
fn input_most_common() {
    let input = include_str!("input.txt");

    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("Expected digit"))
        .collect();

    assert_eq!(Solution::multiply_most_common_ids(ids), 41573070);
}

#[test]
fn basic_most_common_in_easier_way() {
    let ids = vec![
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    assert_eq!(
        Solution::multiply_most_common_ids_in_easier_way(ids),
        186276
    );
}

#[test]
fn input_most_common_in_easier_way() {
    let input = include_str!("input.txt");

    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("Expected digit"))
        .collect();

    assert_eq!(
        Solution::multiply_most_common_ids_in_easier_way(ids),
        41573070
    );
}

#[test]
fn basic_least_common() {
    let ids = vec![
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    assert_eq!(Solution::multiply_least_common_ids(ids), 193050);
}

#[test]
fn input_least_common() {
    let input = include_str!("input.txt");

    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("Expected digit"))
        .collect();

    assert_eq!(Solution::multiply_least_common_ids(ids), 171338496);
}
