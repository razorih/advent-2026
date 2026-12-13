#![allow(dead_code)]

use std::{
    fmt::Display,
    ops::{Bound, RangeBounds},
};

#[derive(Debug, Clone)]
pub struct Grid<T> {
    content: Vec<T>,
    width: usize,
    height: usize,
}

impl<T: Copy> Grid<T> {
    pub fn new(content: &str, transform: impl Fn(char, (usize, usize)) -> T) -> Self {
        // count number of lines (ignoring empty lines) and length with of first line
        let height = content.lines().filter(|line| !line.is_empty()).count();
        let width = content.lines().next().unwrap().len();

        let content: Vec<T> = content
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .enumerate()
            .map(|(i, c)| transform(c, (i % width, i / width)))
            .collect();

        // make sure we have an actual grid
        debug_assert_eq!(content.len(), height * width);

        Self {
            content,
            width,
            height,
        }
    }

    pub fn from_vec_and_dimensions(content: Vec<T>, width: usize, height: usize) -> Self {
        if content.len() != width * height {
            panic!("invalid grid dimensions");
        }

        Self {
            content,
            width,
            height,
        }
    }

    fn content(&self) -> &[T] {
        self.content.as_slice()
    }

    fn content_mut(&mut self) -> &mut [T] {
        self.content.as_mut_slice()
    }

    pub fn at(&self, col: usize, row: usize) -> Option<T> {
        if col >= self.width || row >= self.height {
            return None;
        }

        let index = col + row * self.width;
        self.content.get(index).copied()
    }

    pub fn at_mut(&mut self, col: usize, row: usize) -> Option<&mut T> {
        if col >= self.width || row >= self.height {
            return None;
        }

        let index = col + row * self.width;
        self.content.get_mut(index)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn iter_indexed(&self) -> impl Iterator<Item = ((usize, usize), &T)> {
        let width = self.width();
        self.content.iter().enumerate().map(move |(i, c)| {
            let pos = (i % width, i / width);
            (pos, c)
        })
    }

    pub fn iter_indexed_mut(&mut self) -> impl Iterator<Item = ((usize, usize), &mut T)> {
        let width = self.width();
        self.content.iter_mut().enumerate().map(move |(i, c)| {
            let pos = (i % width, i / width);
            (pos, c)
        })
    }

    /// Find position of one item by some predicate.
    ///
    /// Useful for finding starting positions etc..
    pub fn find_one_pos_by(&self, pred: impl Fn(T) -> bool) -> Option<(usize, usize)> {
        for (pos, &t) in self.iter_indexed() {
            if pred(t) {
                return Some(pos);
            }
        }
        None
    }

    /// Get an iterator over given row
    ///
    /// Returns an empty iterator if row is out of bounds
    pub fn iter_row(&self, row: usize) -> impl Iterator<Item = T> {
        self.content
            .iter()
            .skip(row * self.width)
            .take(self.width)
            .copied()
    }

    /// Get an iterator over given column
    ///
    /// Returns an empty iterator if column is out of bounds
    pub fn iter_col(&self, col: usize) -> impl Iterator<Item = T> {
        self.content.iter().skip(col).step_by(self.width).copied()
    }

    /// Transposes itself in-place if the grid is square
    ///
    /// Panics if the grid is not square
    ///
    /// Pseudocode from:
    /// https://en.wikipedia.org/wiki/In-place_matrix_transposition#Square_matrices
    pub fn transpose_square(&mut self) {
        if self.width != self.height {
            panic!("grid is not square");
        }

        #[allow(non_snake_case)]
        let N = self.width;

        for row in 0..N - 1 {
            for col in row + 1..N {
                let src = row * N + col;
                let dst = col * N + row;

                self.content.swap(src, dst);
            }
        }
    }

    /// Creates a transposed copy of the grid
    ///
    /// If your grid is a square,
    /// you may want to use [`Self::transpose_square`] instead
    pub fn clone_transposed(&self) -> Self {
        // all elements will be overwritten
        // so this is just an allocation
        // without needing T: Default or MaybeUninit
        let mut new_content = self.content.clone();

        for row in 0..self.height {
            for col in 0..self.width {
                let src = row * self.width + col;
                let dst = col * self.height + row;

                new_content[dst] = self.content[src];
            }
        }

        Grid {
            content: new_content,
            width: self.height,
            height: self.width,
        }
    }

    /// Extract a subgrid by index range from this grid.
    ///
    /// Accepts built-in range types like `..`, `a..b`, etc.
    ///
    /// `Grid::clone_subgrid(.., ..)` is equivalent to `.clone()`
    ///
    /// Panics if `cols` or `rows` is out of grid bounds.
    pub fn clone_subgrid(
        &self,
        cols: impl RangeBounds<usize>,
        rows: impl RangeBounds<usize>,
    ) -> Grid<T> {
        // calculate new grid width and height
        let start_col: usize = match cols.start_bound() {
            Bound::Included(start) => *start,
            Bound::Excluded(start) => *start + 1,
            Bound::Unbounded => 0,
        };
        let end_col: usize = match cols.end_bound() {
            Bound::Included(end) => *end + 1,
            Bound::Excluded(end) => *end,
            Bound::Unbounded => self.width(),
        };
        let start_row: usize = match rows.start_bound() {
            Bound::Included(start) => *start,
            Bound::Excluded(start) => *start + 1,
            Bound::Unbounded => 0,
        };
        let end_row: usize = match rows.end_bound() {
            Bound::Included(end) => *end + 1,
            Bound::Excluded(end) => *end,
            Bound::Unbounded => self.height(),
        };
        let width = end_col.checked_sub(start_col).expect("invalid new width");
        let height = end_row.checked_sub(start_row).expect("invalid new height");

        let mut content: Vec<T> = Vec::with_capacity(width * height);
        // TODO: could be smarter (extract row slices and extend)
        for ((col, row), &item) in self.iter_indexed() {
            if cols.contains(&col) && rows.contains(&row) {
                content.push(item);
            }
        }

        Self::from_vec_and_dimensions(content, width, height)
    }
}

impl<T> Display for Grid<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in 0..self.height {
            for col in 0..self.width {
                let index = col + row * self.width;
                write!(f, "{}", self.content[index])?;
            }

            if row + 1 != self.height {
                // print newline if this isn't the last row
                write!(f, "\n")?;
            }
        }

        Ok(())
    }
}
