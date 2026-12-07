//! Custom array-backed binary **Min-Heap Priority Queue** (`MinHeap<T>`) implemented from scratch.
//!
//! A binary min-heap stores elements in a contiguous `Vec<T>` representing a complete binary tree
//! that satisfies the **min-heap property** at every node:
//!
//! $$\text{data}[\text{parent}(i)] \le \text{data}[i] \quad \forall i > 0$$
//!
//! Implements: OVR-01, OVR-02, ALG-01, ALG-02, ALG-06

/// A binary **Min-Heap Priority Queue** backed by a contiguous `Vec<T>`.
///
/// For any 0-indexed node at index `i`:
/// - `parent(i) = (i - 1) / 2` (for `i > 0`)
/// - `left_child(i) = 2 * i + 1`
/// - `right_child(i) = 2 * i + 2`
///
/// Invariant: `self.data[parent(i)] <= self.data[i]` for all `0 < i < self.data.len()`.
#[derive(Clone, Debug)]
pub struct MinHeap<T> {
    data: Vec<T>,
}

impl<T: Ord> MinHeap<T> {
    // Builds a valid min heap from an array in O(n) time using bottom-up heapify
    pub fn from_vec(vec: Vec<T>) -> Self {
        // Initialize the data with the desired values
        let mut heap = Self { data: vec };
        // Get the data length
        let n = heap.data.len();

        // Indices 0 .. n/2 have children and need sifting down
        if n > 1 {
            // Iterate from n / 2 down to 0
            for idx in (0..(n / 2)).rev() {
                // Sift down each value at the current index
                heap.sift_down(idx);
            }
        }

        // return the now valid heap
        heap
    }

    // Inserts a new element into the min-heap in O(log n) time
    #[inline]
    pub fn push(&mut self, item: T) {
        let new_idx = self.data.len();
        self.data.push(item);
        self.sift_up(new_idx);
    }
    
    // Removes and returns the minimum element (the root) from the min-heap in O(log n) time
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        // If empty, return null (None is rust equivalent)
        if self.data.is_empty() {
            return None;
        }

        // Swap the root with the last element and remove the old root in O(1)
        let min_item = self.data.swap_remove(0);

        // Sift the displaced leaf down from the root to restore the min-heap invariant
        if !self.data.is_empty() {
            self.sift_down(0);
        }

        // return the minimum item (old root)
        Some(min_item)
    }

    #[inline]
    const fn parent(index: usize) -> usize {
        (index - 1) / 2
    }

    #[inline]
    const fn left_child(index: usize) -> usize {
        2 * index + 1
    }

    #[inline]
    const fn right_child(index: usize) -> usize {
        2 * index + 2
    }

    // Restores the min-heap invariant (`data[parent] <= data[child]`) upward from `idx`
    #[inline]
    fn sift_up(&mut self, mut idx: usize) {
        // Check each parent node starting from the bottom
        while idx > 0 {
            // Get parent index
            let parent_idx = Self::parent(idx);
            // Check swap condition
            if self.data[idx] < self.data[parent_idx] {
                // Swap is needed
                self.data.swap(idx, parent_idx);
                idx = parent_idx;
            } else {
                // Swap isn't needed, and therefore, all upstream nodes are also good
                break;
            }
        }
    }

    // Restores the min-heap invariant (`data[parent] <= data[child]`) downward from `idx`
    // @input idx: is the index for where the sift down operation should start
    #[inline]
    fn sift_down(&mut self, mut idx: usize) {
        // Get the data length
        let len = self.data.len();

        // Rust syntax, equivalent to while(true) / for(;;)
        loop {
            // Get the left child (first child) index
            let left = Self::left_child(idx);
            // If its out of bounds, we have hit a leaf and can stop
            if left >= len {
                break;
            }

            // Get the right child index
            let right = Self::right_child(idx);
            // Find the smallest child index
            // Rust syntax, because rust is cool, every block can return data,
            //   This is equivalent to the Elvis / ternary operator
            let smallest_child = if right < len && self.data[right] < self.data[left] {
                // The right is smaller, return that index
                right
            } else {
                // The left is smaller, return that index
                left
            };

            // Swap parent data with smallest child data if necessary
            if self.data[smallest_child] < self.data[idx] {
                self.data.swap(idx, smallest_child);
                // Update current search index
                idx = smallest_child;
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_vec_pop_and_push() {
        let mut heap = MinHeap::from_vec(vec![19, 3, 17, 1, 2, 25, 7, -4, 0, 3]);
        heap.push(-10);
        heap.push(5);

        let mut popped = Vec::new();
        while let Some(v) = heap.pop() {
            popped.push(v);
        }

        assert_eq!(popped, vec![-10, -4, 0, 1, 2, 3, 3, 5, 7, 17, 19, 25]);
    }
}
