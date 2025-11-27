use std::cmp::min;

pub fn find_min<T>(arr: &[T]) -> &T
    where T: PartialEq + Ord {
        let mut m = &arr[0];
        for i in 1..arr.len() {
            m = min(m, &arr[i]);
        }
        m

    }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = find_min(&[1,2,3,4,5,6]);
        assert_eq!(*result, 6);
    }
}
