use linrow::{matrix::Matrix, operation_logger::NoopLogger};

/// Solves an augmented matrix `[A | B]`
pub fn solve_augmented_matrix(
    // Outer is row, inner is column-wide, so matrix[row][column] is the element at (row, column)
    matrix: Vec<Vec<f32>>,
    variable_count: usize, // How wide is A
) -> Vec<Option<Vec<f32>>> {
    let row_count = matrix.len();

    let mut solutions = vec![None; variable_count];

    // Reduce the augmented matrix to reduced row echelon form
    // https://docs.rs/crate/linrow/latest/source/src/matrix.rs#447
    let mut reduced = Matrix::new(matrix).unwrap();
    reduced.reduced_row_echelon(&mut NoopLogger {});

    for row in 0..row_count {
        // Snap A/B apart again
        let (a_side, b_side) = reduced[row].split_at(variable_count);

        // Find all non-zero values in the LHS, and their co-ords
        let nonzero: Vec<(usize, &f32)> = a_side
            .iter()
            .enumerate()
            .filter(|(_, value)| value.abs() > 0.01)
            .collect();
        if nonzero.is_empty() {
            continue;
        }

        if nonzero.len() > 1 {
            continue; // more than one unknown still
        }

        let (column, pivot_weight) = nonzero[0];
        // For each result column, divide by pivot weight to get the solution
        let results = b_side
            .iter()
            .map(|value| value / pivot_weight)
            .collect::<Vec<_>>();

        solutions[column] = Some(results);
    }
    solutions
}
