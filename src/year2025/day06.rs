//! # Day 6: Trash Compactor
//!
//! Part 1 reads each problem's numbers along the rows. Part 2 reads the worksheet column by
//! column from the right, building one number per column and applying an operator when it
//! appears.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Add,
    Multiply,
}

#[derive(Debug)]
struct Column {
    numbers: Vec<i64>,
    operation: Operation,
}

/// The parts read the worksheet's digits along different axes, so the raw text is shared.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let mut sum: i64 = 0;
    for col in row_columns(input) {
        let result: i64 = match col.operation {
            Operation::Add => col.numbers.iter().sum(),
            Operation::Multiply => col.numbers.iter().product(),
        };
        sum += result;
    }
    sum as usize
}

pub fn part2(input: &str) -> usize {
    let lines: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();

    // Find the maximum line length to know how far right we need to go
    let max_len = lines.iter().map(|l| l.len()).max().unwrap_or(0);

    let mut sum: i64 = 0;
    let mut current_numbers: Vec<i64> = Vec::new();

    // Process columns from RIGHT to LEFT
    for col_idx in (0..max_len).rev() {
        let mut number = None;
        let mut operation: Option<Operation> = None;

        // Read this column from TOP to BOTTOM
        for line in &lines {
            match line.get(col_idx) {
                Some(&ch) if ch.is_ascii_digit() => {
                    number = Some(number.unwrap_or(0) * 10 + (ch - b'0') as i64);
                }
                Some(b'+') => operation = Some(Operation::Add),
                Some(b'*') => operation = Some(Operation::Multiply),
                _ => {}
            }
        }

        // If we collected digits, they form a number
        if let Some(num) = number {
            current_numbers.push(num);
        }

        // If we found an operation, apply it to all collected numbers
        if let Some(op) = operation
            && !current_numbers.is_empty()
        {
            let result = match op {
                Operation::Add => current_numbers.iter().sum::<i64>(),
                Operation::Multiply => current_numbers.iter().product::<i64>(),
            };
            sum += result;
            current_numbers.clear();
        }
    }

    sum as usize
}

/// Reads the problems with their numbers written along the rows (part 1).
fn row_columns(input: &str) -> Vec<Column> {
    let lines: Vec<&str> = input.lines().collect();

    // Last line contains operations
    let Some((ops_line, number_lines)) = lines.split_last() else {
        return vec![];
    };

    // Parse operations
    let operations: Vec<Operation> = ops_line
        .chars()
        .filter_map(|ch| match ch {
            '+' => Some(Operation::Add),
            '*' => Some(Operation::Multiply),
            _ => None,
        })
        .collect();

    // Parse numbers from each line (whitespace-separated)
    let rows: Vec<Vec<i64>> = number_lines
        .iter()
        .map(|line| {
            line.split_whitespace()
                .filter_map(|s| s.parse::<i64>().ok())
                .collect()
        })
        .collect();

    // Transpose: convert rows to columns
    let mut columns = Vec::new();
    for (col_idx, &operation) in operations.iter().enumerate() {
        let numbers: Vec<i64> = rows
            .iter()
            .filter_map(|row| row.get(col_idx).copied())
            .collect();
        if !numbers.is_empty() {
            columns.push(Column { numbers, operation });
        }
    }

    columns
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "123 328  51 64
 45 64  387 23
  6 98  215 314
*   +   *   +  ";

    #[test]
    fn test_parse() {
        assert_eq!(row_columns(EXAMPLE).len(), 4);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(parse(EXAMPLE)), 4277556);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(parse(EXAMPLE)), 3263827);
    }
}
