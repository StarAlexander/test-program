use std::cmp::max;

pub fn find_max<T>(arr: &[T]) -> &T
    where T: PartialEq + Ord {
        let mut m = &arr[0];
        for i in 1..arr.len() {
            m = max(m, &arr[i]);
        }
        m

    }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = find_max(&[1,2,3,4,5,6]);
        assert_eq!(*result, 6);
    }
}
