#[test]
fn test_count_future_struct() {
    let source_code = get_source_code();
    let has_struct = source_code.contains("struct CountFuture");
    let has_count_field = source_code.contains("count") && source_code.contains("u32");
    assert!(has_struct && has_count_field,
            "CountFuture struct should be defined with a count field of type u32");
}

#[test]
fn test_future_trait_implementation() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::CountFuture;
        use std::future::Future;
        use std::pin::Pin;
        use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

        unsafe fn noop_clone(_: *const ()) -> RawWaker {
            noop_raw_waker()
        }
        unsafe fn noop(_: *const ()) {}

        fn noop_raw_waker() -> RawWaker {
            RawWaker::new(
                std::ptr::null(),
                &RawWakerVTable::new(noop_clone, noop, noop, noop),
            )
        }

        fn noop_waker() -> Waker {
            unsafe { Waker::from_raw(noop_raw_waker()) }
        }

        let mut future = CountFuture { count: 0 };
        let mut pinned = Pin::new(&mut future);
        let waker = noop_waker();
        let mut context = Context::from_waker(&waker);

        // First poll should return Pending
        let result1 = pinned.as_mut().poll(&mut context);
        assert!(matches!(result1, Poll::Pending), "First poll should return Pending");

        // Second poll should return Pending
        let result2 = pinned.as_mut().poll(&mut context);
        assert!(matches!(result2, Poll::Pending), "Second poll should return Pending");

        // Third poll should return Ready
        let result3 = pinned.as_mut().poll(&mut context);
        assert!(matches!(result3, Poll::Ready(_)), "Third poll should return Ready");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_impl = source_code.contains("impl Future for CountFuture");
        let has_output = source_code.contains("type Output");
        assert!(has_impl && has_output, "CountFuture should implement the Future trait with Output type");
    }
}

#[test]
fn test_waker_usage() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::CountFuture;
        use std::future::Future;
        use std::pin::Pin;
        use std::sync::{Arc, Mutex};
        use std::task::{Context, RawWaker, RawWakerVTable, Waker};

        let wake_count = Arc::new(Mutex::new(0));
        let wake_count_clone = wake_count.clone();

        unsafe fn wake_clone(data: *const ()) -> RawWaker {
            unsafe {
                Arc::increment_strong_count(data as *const Mutex<i32>);
            }
            RawWaker::new(data, &VTABLE)
        }

        unsafe fn wake(data: *const ()) {
            let arc = unsafe { Arc::from_raw(data as *const Mutex<i32>) };
            *arc.lock().unwrap() += 1;
        }

        unsafe fn wake_by_ref(data: *const ()) {
            let arc = unsafe { Arc::from_raw(data as *const Mutex<i32>) };
            *arc.lock().unwrap() += 1;
            std::mem::forget(arc);
        }

        unsafe fn drop_waker(data: *const ()) {
            unsafe {
                Arc::decrement_strong_count(data as *const Mutex<i32>);
            }
        }

        static VTABLE: RawWakerVTable = RawWakerVTable::new(wake_clone, wake, wake_by_ref, drop_waker);

        fn counting_waker(count: Arc<Mutex<i32>>) -> Waker {
            let raw = RawWaker::new(Arc::into_raw(count) as *const (), &VTABLE);
            unsafe { Waker::from_raw(raw) }
        }

        let mut future = CountFuture { count: 0 };
        let mut pinned = Pin::new(&mut future);
        let waker = counting_waker(wake_count_clone);
        let mut context = Context::from_waker(&waker);

        // Poll twice to trigger waker calls
        let _ = pinned.as_mut().poll(&mut context);
        let _ = pinned.as_mut().poll(&mut context);

        let wakes = *wake_count.lock().unwrap();
        assert!(wakes >= 2, "Waker should be called at least twice (got {} calls)", wakes);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_waker_usage = source_code.contains("cx.waker()") || source_code.contains("waker");
        assert!(has_waker_usage, "Implementation should use the waker from context");
    }
}

fn get_source_code() -> &'static str {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        include_str!("solution.rs")
    }
    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        include_str!("../main.rs")
    }
}
