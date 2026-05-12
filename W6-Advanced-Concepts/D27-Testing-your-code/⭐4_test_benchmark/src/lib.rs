// Without pre-allocation (slower)
pub fn vec_without_capacity(n: usize) -> Vec<i32> {
    let mut vec = Vec::new();
    for i in 0..n {
        vec.push(i as i32);
    }
    vec
}

// With pre-allocation (faster)
pub fn vec_with_capacity(n: usize) -> Vec<i32> {
    let mut vec = Vec::with_capacity(n);
    for i in 0..n {
        vec.push(i as i32);
    }
    vec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vec_without_capacity() {
        let vec = vec_without_capacity(5);
        assert_eq!(vec, vec![0, 1, 2, 3, 4]);
        assert_eq!(vec.len(), 5);
    }

    #[test]
    fn test_vec_with_capacity() {
        let vec = vec_with_capacity(5);
        assert_eq!(vec, vec![0, 1, 2, 3, 4]);
        assert_eq!(vec.len(), 5);
    }

    #[test]
    fn test_both_match() {
        let n = 100;
        assert_eq!(vec_without_capacity(n), vec_with_capacity(n));
    }
}
