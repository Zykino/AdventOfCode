use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

pub fn get_most_commons(list: &[usize], n: usize) -> usize {
    let map = count_ids(list);

    let mut heap = BinaryHeap::with_capacity(map.len());
    map.iter().for_each(|(k, v)| heap.push((*v, *k)));

    heap.into_iter_sorted().take(n).map(|(_v, k)| k).product()
}

pub fn get_least_commons(list: &[usize], n: usize) -> usize {
    let map = count_ids(list);

    let mut heap = BinaryHeap::with_capacity(map.len());
    map.iter().for_each(|(k, v)| heap.push((Reverse(*v), *k))); // Issue: Even with reversed values I sometime get (3, 993) instead of (2, 449) ??

    heap.into_iter_sorted().take(n).map(|(_v, k)| k).product()
}

fn count_ids(list: &[usize]) -> HashMap<usize, i32> {
    let mut map = HashMap::new();

    list.iter().for_each(|v| {
        map.entry(*v).and_modify(|e| *e += 1).or_insert(1);
    });

    map
}
