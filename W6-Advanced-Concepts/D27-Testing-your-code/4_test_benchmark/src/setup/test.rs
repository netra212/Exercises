#[test]
fn test_vec_without_capacity() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::vec_without_capacity;
        let vec = vec_without_capacity(5);
        assert_eq!(vec, vec![0, 1, 2, 3, 4]);
        assert_eq!(vec.len(), 5);

        let vec_large = vec_without_capacity(100);
        assert_eq!(vec_large.len(), 100);
        assert_eq!(vec_large[0], 0);
        assert_eq!(vec_large[99], 99);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::vec_without_capacity;
        let vec = vec_without_capacity(5);
        assert_eq!(vec.len(), 5);
    }
}

#[test]
fn test_vec_with_capacity() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::vec_with_capacity;
        let vec = vec_with_capacity(5);
        assert_eq!(vec, vec![0, 1, 2, 3, 4]);
        assert_eq!(vec.len(), 5);
        assert_eq!(vec.capacity(), 5, "Vector should have exact capacity of 5");

        let vec_large = vec_with_capacity(100);
        assert_eq!(vec_large.len(), 100);
        assert_eq!(vec_large.capacity(), 100, "Vector should have exact capacity of 100");
        assert_eq!(vec_large[0], 0);
        assert_eq!(vec_large[99], 99);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        use crate::vec_with_capacity;
        let vec = vec_with_capacity(5);
        assert_eq!(vec.len(), 5);
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../lib.rs")
    }
}
