use std::{cmp::Reverse, collections::BinaryHeap};

pub struct MinHeap<T>(BinaryHeap<Reverse<T>>);

impl<T> MinHeap<T> {
    pub fn new() -> Self {
        let bh: BinaryHeap<Reverse<T>> = BinaryHeap::new();
        Self(bh)
    }
}

impl<T: Ord> MinHeap<T> {
    pub fn push(&mut self, item: T) {
        self.0.push(Reverse(item));
    }

    pub fn pop(&mut self) -> Option<T> {
        self.0.pop().map(|rev| rev.0)
    }
}

impl<T: Ord> FromIterator<T> for MinHeap<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut heap = MinHeap::new();
        for item in iter {
            heap.push(item);
        }
        heap
    }
}