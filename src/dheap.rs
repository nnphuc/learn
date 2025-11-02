use std::collections::HashMap;

pub struct DHeap<K, V> {
    data: Vec<(K, V)>,
    d: usize,                     // Number of children per node
    positions: HashMap<K, usize>, // Maps keys to their positions in the heap
}

impl<K: Ord + Clone + std::hash::Hash + Eq, V> DHeap<K, V> {
    /// Creates a new d-ary min-heap with the specified branching factor
    pub fn new(d: usize) -> Self {
        assert!(d >= 2, "d must be at least 2");
        DHeap {
            data: Vec::new(),
            d,
            positions: HashMap::new(),
        }
    }

    /// Creates a new d-ary min-heap with specified capacity
    pub fn with_capacity(d: usize, capacity: usize) -> Self {
        assert!(d >= 2, "d must be at least 2");
        DHeap {
            data: Vec::with_capacity(capacity),
            d,
            positions: HashMap::with_capacity(capacity),
        }
    }

    /// Returns the index of the parent node
    #[inline]
    fn parent(&self, i: usize) -> usize {
        (i - 1) / self.d
    }

    /// Returns the index of the k-th child (0-indexed)
    #[inline]
    fn child(&self, i: usize, k: usize) -> usize {
        self.d * i + k + 1
    }

    /// Returns the index of the first child
    #[inline]
    fn first_child(&self, i: usize) -> usize {
        self.d * i + 1
    }

    /// Swaps two elements and updates their positions in the HashMap
    fn swap(&mut self, i: usize, j: usize) {
        self.data.swap(i, j);
        self.positions.insert(self.data[i].0.clone(), i);
        self.positions.insert(self.data[j].0.clone(), j);
    }

    /// Bubbles up the element at index i
    fn heapify_up(&mut self, mut i: usize) {
        while i > 0 {
            let parent = self.parent(i);
            if self.data[i].0 < self.data[parent].0 {
                self.swap(i, parent);
                i = parent;
            } else {
                break;
            }
        }
    }

    /// Bubbles down the element at index i
    fn heapify_down(&mut self, mut i: usize) {
        loop {
            let first_child = self.first_child(i);

            // If no children, we're done
            if first_child >= self.data.len() {
                break;
            }

            // Find the smallest child
            let mut smallest = first_child;
            let last_child = std::cmp::min(first_child + self.d, self.data.len());

            for j in (first_child + 1)..last_child {
                if self.data[j].0 < self.data[smallest].0 {
                    smallest = j;
                }
            }

            // If current element is smaller than smallest child, we're done
            if self.data[i].0 <= self.data[smallest].0 {
                break;
            }

            // Swap with smallest child and continue
            self.swap(i, smallest);
            i = smallest;
        }
    }

    /// Inserts a new key-value pair into the heap
    pub fn push(&mut self, key: K, value: V) {
        let idx = self.data.len();
        self.data.push((key.clone(), value));
        self.positions.insert(key, idx);
        self.heapify_up(idx);
    }

    /// Removes and returns the minimum element (root) from the heap
    pub fn pop(&mut self) -> Option<(K, V)> {
        if self.data.is_empty() {
            return None;
        }

        let last_idx = self.data.len() - 1;
        self.swap(0, last_idx);
        let result = self.data.pop();

        if let Some((ref key, _)) = result {
            self.positions.remove(key);
        }

        if !self.data.is_empty() {
            self.heapify_down(0);
        }

        result
    }

    /// Returns a reference to the minimum element without removing it
    pub fn peek(&self) -> Option<&(K, V)> {
        self.data.first()
    }

    /// Changes the key of an existing element and restores heap property
    /// Returns true if the key was found and updated, false otherwise
    pub fn change_key(&mut self, old_key: &K, new_key: K) -> bool {
        if let Some(&pos) = self.positions.get(old_key) {
            // Remove old key from positions map
            self.positions.remove(old_key);

            // Update the key in data
            let old_key_cmp = self.data[pos].0.clone();
            self.data[pos].0 = new_key.clone();

            // Insert new key into positions map
            self.positions.insert(new_key.clone(), pos);

            // Restore heap property
            if new_key < old_key_cmp {
                // Key decreased, bubble up
                self.heapify_up(pos);
            } else if new_key > old_key_cmp {
                // Key increased, bubble down
                self.heapify_down(pos);
            }
            // If keys are equal, no change needed

            true
        } else {
            false
        }
    }

    /// Checks if the heap contains a specific key
    pub fn contains_key(&self, key: &K) -> bool {
        self.positions.contains_key(key)
    }

    /// Gets a reference to the value associated with a key
    pub fn get(&self, key: &K) -> Option<&V> {
        self.positions.get(key).map(|&pos| &self.data[pos].1)
    }

    /// Gets a mutable reference to the value associated with a key
    /// Note: This does not allow modifying the key, which would break heap property
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        if let Some(&pos) = self.positions.get(key) {
            Some(&mut self.data[pos].1)
        } else {
            None
        }
    }

    /// Returns the number of elements in the heap
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Returns true if the heap is empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Clears all elements from the heap
    pub fn clear(&mut self) {
        self.data.clear();
        self.positions.clear();
    }

    /// Returns the branching factor of the heap
    pub fn branching_factor(&self) -> usize {
        self.d
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_heap() {
        let heap: DHeap<i32, String> = DHeap::new(3);
        assert_eq!(heap.len(), 0);
        assert!(heap.is_empty());
        assert_eq!(heap.branching_factor(), 3);
    }

    #[test]
    fn test_push_and_peek() {
        let mut heap = DHeap::new(2);
        heap.push(5, "five");
        heap.push(3, "three");
        heap.push(7, "seven");
        heap.push(1, "one");

        assert_eq!(heap.peek(), Some(&(1, "one")));
        assert_eq!(heap.len(), 4);
    }

    #[test]
    fn test_pop() {
        let mut heap = DHeap::new(3);
        heap.push(5, "five");
        heap.push(3, "three");
        heap.push(7, "seven");
        heap.push(1, "one");
        heap.push(9, "nine");
        heap.push(2, "two");

        assert_eq!(heap.pop(), Some((1, "one")));
        assert_eq!(heap.pop(), Some((2, "two")));
        assert_eq!(heap.pop(), Some((3, "three")));
        assert_eq!(heap.pop(), Some((5, "five")));
        assert_eq!(heap.pop(), Some((7, "seven")));
        assert_eq!(heap.pop(), Some((9, "nine")));
        assert_eq!(heap.pop(), None);
    }

    #[test]
    fn test_different_branching_factors() {
        // Test with binary heap (d=2)
        let mut heap2 = DHeap::new(2);
        for i in (0..10).rev() {
            heap2.push(i, format!("value_{}", i));
        }
        for i in 0..10 {
            assert_eq!(heap2.pop(), Some((i, format!("value_{}", i))));
        }

        // Test with 4-ary heap
        let mut heap4 = DHeap::new(4);
        for i in (0..10).rev() {
            heap4.push(i, format!("value_{}", i));
        }
        for i in 0..10 {
            assert_eq!(heap4.pop(), Some((i, format!("value_{}", i))));
        }
    }

    #[test]
    fn test_clear() {
        let mut heap = DHeap::new(3);
        heap.push(1, "one");
        heap.push(2, "two");
        heap.push(3, "three");

        heap.clear();
        assert!(heap.is_empty());
        assert_eq!(heap.len(), 0);
    }

    #[test]
    #[should_panic(expected = "d must be at least 2")]
    fn test_invalid_branching_factor() {
        let _heap: DHeap<i32, String> = DHeap::new(1);
    }

    #[test]
    fn test_insert_and_print() {
        let mut heap = DHeap::new(3);
        heap.push(10, "ten");
        heap.push(4, "four");
        heap.push(15, "fifteen");
        heap.push(2, "two");
        heap.push(8, "eight");

        let mut result = Vec::new();
        while let Some(val) = heap.pop() {
            result.push(val);
        }

        assert_eq!(
            result,
            vec![
                (2, "two"),
                (4, "four"),
                (8, "eight"),
                (10, "ten"),
                (15, "fifteen")
            ]
        );
    }

    #[test]
    fn test_change_key_decrease() {
        let mut heap = DHeap::new(3);
        heap.push(10, "ten");
        heap.push(20, "twenty");
        heap.push(30, "thirty");
        heap.push(15, "fifteen");

        // Decrease key from 20 to 5
        assert!(heap.change_key(&20, 5));
        assert_eq!(heap.peek(), Some(&(5, "twenty")));
        assert!(heap.contains_key(&5));
        assert!(!heap.contains_key(&20));
    }

    #[test]
    fn test_change_key_increase() {
        let mut heap = DHeap::new(3);
        heap.push(10, "ten");
        heap.push(5, "five");
        heap.push(30, "thirty");
        heap.push(15, "fifteen");

        // Increase key from 5 to 25
        assert!(heap.change_key(&5, 25));
        assert_eq!(heap.peek(), Some(&(10, "ten")));
        assert!(heap.contains_key(&25));
        assert!(!heap.contains_key(&5));

        // Verify heap order is maintained
        assert_eq!(heap.pop(), Some((10, "ten")));
        assert_eq!(heap.pop(), Some((15, "fifteen")));
        assert_eq!(heap.pop(), Some((25, "five")));
        assert_eq!(heap.pop(), Some((30, "thirty")));
    }

    #[test]
    fn test_change_key_not_found() {
        let mut heap = DHeap::new(3);
        heap.push(10, "ten");
        heap.push(20, "twenty");

        assert!(!heap.change_key(&999, 5));
    }

    #[test]
    fn test_contains_key() {
        let mut heap = DHeap::new(3);
        heap.push(10, "ten");
        heap.push(20, "twenty");

        assert!(heap.contains_key(&10));
        assert!(heap.contains_key(&20));
        assert!(!heap.contains_key(&30));

        heap.pop();
        assert!(!heap.contains_key(&10));
    }

    #[test]
    fn test_get_and_get_mut() {
        let mut heap = DHeap::new(3);
        heap.push(10, "ten");
        heap.push(20, "twenty");
        heap.push(30, "thirty");

        assert_eq!(heap.get(&20), Some(&"twenty"));
        assert_eq!(heap.get(&999), None);

        // Modify value without changing key
        if let Some(val) = heap.get_mut(&20) {
            *val = "TWENTY";
        }
        assert_eq!(heap.get(&20), Some(&"TWENTY"));

        // Heap order should still be maintained
        assert_eq!(heap.pop().map(|(k, _)| k), Some(10));
    }

    // test insert data, update, change key, and print order
    #[test]
    fn test_insert_update_changekey_print() {
        let mut heap = DHeap::new(3);
        heap.push(50, "fifty");
        heap.push(20, "twenty");
        heap.push(30, "thirty");
        heap.push(10, "ten");
        heap.push(40, "forty");

        // Update value for key 30
        if let Some(val) = heap.get_mut(&30) {
            *val = "THIRTY";
        }

        // Change key from 40 to 5
        assert!(heap.change_key(&40, 5));

        let mut result = Vec::new();
        while let Some(val) = heap.pop() {
            result.push(val);
        }

        println!("result: {:?}", result);
    }
}
