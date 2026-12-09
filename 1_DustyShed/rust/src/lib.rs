use std::collections::HashMap;

pub struct Solution;

enum FrequencyOrder {
    Ascending,
    Descending,
}

impl Solution {
    pub fn multiply_most_common_ids(ids: Vec<i32>) -> i32 {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        let mut most_common: [(i32, usize); 3] = [(0, 0); 3];
        for &id in ids.iter() {
            let count = counts.entry(id).or_insert(0);
            *count += 1;

            let mut index = match most_common
                .iter()
                .position(|&(saved_id, saved_count)| saved_count > 0 && saved_id == id)
            {
                Some(index) => index,
                None if *count > most_common[2].1 => 2,
                None => continue,
            };

            most_common[index] = (id, *count);

            while index > 0 && most_common[index].1 > most_common[index - 1].1 {
                most_common.swap(index, index - 1);
                index -= 1;
            }
        }

        Self::multiply(most_common)
    }

    pub fn multiply_most_common_ids_in_easier_way(ids: Vec<i32>) -> i32 {
        Self::multiply(Self::select_three_ids(&ids, FrequencyOrder::Descending))
    }

    pub fn multiply_least_common_ids(ids: Vec<i32>) -> i32 {
        Self::multiply(Self::select_three_ids(&ids, FrequencyOrder::Ascending))
    }

    fn select_three_ids(ids: &[i32], order: FrequencyOrder) -> [(i32, usize); 3] {
        let mut counts: HashMap<i32, usize> = HashMap::new();
        for &id in ids {
            *counts.entry(id).or_insert(0) += 1;
        }
        let mut ranked: Vec<_> = counts.into_iter().collect();
        match order {
            FrequencyOrder::Ascending => ranked.sort_unstable_by(|a, b| a.1.cmp(&b.1)),
            FrequencyOrder::Descending => ranked.sort_unstable_by(|a, b| b.1.cmp(&a.1)),
        }
        [ranked[0], ranked[1], ranked[2]]
    }

    fn multiply(arr: [(i32, usize); 3]) -> i32 {
        let mut result = 1;
        for element in arr.iter() {
            result *= element.0;
        }
        result
    }
}
