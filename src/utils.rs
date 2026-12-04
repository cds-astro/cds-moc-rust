use std::mem;
use std::ops::Range;

pub fn flatten<T>(input: &mut Vec<Range<T>>) -> Vec<T> {
  let mut owned_input = Vec::<Range<T>>::new();
  // We swap the content referred by input with a new
  // allocated vector.
  // This fix the problem when ``input`` is freed by reaching out
  // the end of the caller scope.
  mem::swap(&mut owned_input, input);

  let len = owned_input.len() << 1;
  // `from_raw_parts` needs the capacity the buffer was allocated with.
  let cap = owned_input.capacity() << 1;
  let ptr = owned_input.as_mut_ptr() as *mut T;

  mem::forget(owned_input);

  unsafe { Vec::from_raw_parts(ptr, len, cap) }
}

pub fn unflatten<T>(input: &mut Vec<T>) -> Vec<Range<T>> {
  let mut owned_input = Vec::<T>::new();
  // We swap the content refered by input with a new
  // allocated vector.
  // This fix the problem when ``input`` is freed by reaching out
  // the end of the caller scope.
  mem::swap(&mut owned_input, input);

  if owned_input.capacity() & 1 == 1 {
    // An odd capacity cannot be reinterpreted as ranges: copy instead.
    let mut result = Vec::with_capacity(owned_input.len() >> 1);
    let mut it = owned_input.into_iter();
    while let (Some(start), Some(end)) = (it.next(), it.next()) {
      result.push(start..end);
    }
    return result;
  }
  let len = owned_input.len() >> 1;
  // `from_raw_parts` needs the capacity the buffer was allocated with.
  let cap = owned_input.capacity() >> 1;
  let ptr = owned_input.as_mut_ptr() as *mut Range<T>;

  mem::forget(owned_input);

  unsafe { Vec::from_raw_parts(ptr, len, cap) }
}

#[cfg(test)]
mod tests {

  use crate::utils::{flatten, unflatten};
  use std::ops::Range;

  #[test]
  fn test_empty_flatten() {
    let mut empty_ranges = Vec::<Range<u64>>::new();

    let result = flatten(&mut empty_ranges);

    assert_eq!(result, Vec::<u64>::default());
  }

  #[test]
  fn test_flatten_keeps_capacity() {
    let mut ranges = Vec::<Range<u64>>::with_capacity(8);
    ranges.push(0..1);
    let result = flatten(&mut ranges);
    assert_eq!(result, vec![0, 1]);
    assert_eq!(result.capacity(), 16);
  }

  #[test]
  fn test_unflatten_keeps_capacity() {
    let mut values = Vec::<u64>::with_capacity(8);
    values.extend([0, 1]);
    let result = unflatten(&mut values);
    assert_eq!(result, vec![0..1]);
    assert_eq!(result.capacity(), 4);

    let mut odd = vec![0_u64, 1, 2];
    assert_eq!(odd.capacity(), 3);
    assert_eq!(unflatten(&mut odd), vec![0..1]);
  }

  #[test]
  fn test_empty_unflatten() {
    let mut empty_vec = Vec::<u64>::new();

    let result = unflatten(&mut empty_vec);

    assert_eq!(result, vec![]);
  }
}
