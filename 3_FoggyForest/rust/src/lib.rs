pub struct Solution {
    number_of_squares: i32,
    map: Vec<Vec<char>>,
}

const TREE: char = '#';

impl Solution {
    pub fn new(map: Vec<Vec<char>>) -> Self {
        Self {
            number_of_squares: 0,
            map,
        }
    }

    pub fn faster_count_squares(mut self) -> i32 {
        let trees = self.tree_positions();
        for (index, &(y1, x1)) in trees.iter().enumerate() {
            for &(y2, x2) in &trees[index + 1..] {
                if y1 < y2
                    && x1 < x2
                    && y2 - y1 == x2 - x1
                    && self.map[y1][x2] == TREE
                    && self.map[y2][x1] == TREE
                {
                    self.number_of_squares += 1;
                }
            }
        }
        self.number_of_squares
    }

    pub fn faster_count_rotated_squares(mut self) -> i32 {
        let trees = self.tree_positions();
        for (index, &(y1, x1)) in trees.iter().enumerate() {
            for &(y2, x2) in &trees[index + 1..] {
                if self.is_square_diagonal(x1, y1, x2, y2) {
                    self.number_of_squares += 1;
                }
            }
        }
        self.number_of_squares / 2
    }

    pub fn count_rotated_squares(mut self) -> i32 {
        for (y, row) in self.map.iter().enumerate() {
            self.number_of_squares += self.search_diagonals_through_the_row(row, y);
        }
        self.number_of_squares / 2
    }

    pub fn count_squares(mut self) -> i32 {
        for (y, row) in self.map.iter().enumerate() {
            self.number_of_squares += self.search_squares_through_the_row(&row, y);
        }
        return self.number_of_squares;
    }

    fn tree_positions(&self) -> Vec<(usize, usize)> {
        let mut trees = Vec::new();
        for (y, row) in self.map.iter().enumerate() {
            for (x, &field) in row.iter().enumerate() {
                if field == TREE {
                    trees.push((y, x));
                }
            }
        }
        trees
    }

    fn search_diagonals_through_the_row(&self, row: &[char], y: usize) -> i32 {
        let mut count = 0;
        for (x, &field) in row.iter().enumerate() {
            if field == TREE {
                count += self.search_diagonals_from(x, y);
            }
        }
        count
    }

    fn search_diagonals_from(&self, x: usize, y: usize) -> i32 {
        let mut count = 0;
        for (y2, row) in self.map.iter().enumerate().skip(y) {
            let first_x = if y2 == y { x + 1 } else { 0 };
            for (x2, &field) in row.iter().enumerate().skip(first_x) {
                if field == TREE && self.is_square_diagonal(x, y, x2, y2) {
                    count += 1;
                }
            }
        }
        count
    }

    fn is_square_diagonal(&self, x: usize, y: usize, x2: usize, y2: usize) -> bool {
        let (x, y) = (x as isize, y as isize);
        let (x2, y2) = (x2 as isize, y2 as isize);
        let (dx, dy) = (x2 - x, y2 - y);
        let (center_x_twice, center_y_twice) = (x + x2, y + y2);
        let (corner_x_twice, corner_y_twice) = (center_x_twice - dy, center_y_twice + dx);

        if corner_x_twice % 2 != 0 || corner_y_twice % 2 != 0 {
            return false;
        }

        self.has_tree(corner_x_twice / 2, corner_y_twice / 2)
            && self.has_tree((center_x_twice + dy) / 2, (center_y_twice - dx) / 2)
    }

    fn has_tree(&self, x: isize, y: isize) -> bool {
        x >= 0
            && y >= 0
            && self.map.get(y as usize).and_then(|row| row.get(x as usize)) == Some(&TREE)
    }

    fn search_squares_through_the_row(&self, row: &Vec<char>, y: usize) -> i32 {
        let mut count = 0;
        for (x, field) in row.iter().enumerate() {
            if *field == TREE {
                count += self.search_number_of_squares(x, y, row.len());
            }
        }
        count
    }

    fn search_number_of_squares(&self, x: usize, y: usize, row_len: usize) -> i32 {
        let mut count = 0;
        let max_side = (row_len - 1 - x).min(self.map.len() - 1 - y);
        for d in 1..=max_side {
            if self.is_square(x, y, d) {
                count += 1;
            }
        }
        count
    }

    fn is_square(&self, x: usize, y: usize, d: usize) -> bool {
        self.map[y + d][x] == TREE && self.map[y][x + d] == TREE && self.map[y + d][x + d] == TREE
    }
}
