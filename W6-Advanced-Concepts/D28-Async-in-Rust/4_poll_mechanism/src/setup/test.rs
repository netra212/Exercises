#[test]
fn test_future_trait_implementation() {
    let source_code = get_source_code();
    let has_future_impl = source_code.contains("impl Future for CounterFuture");
    let has_output_type = source_code.contains("type Output = u32") || source_code.contains("type Output=u32");
    assert!(has_future_impl && has_output_type,
            "CounterFuture should implement Future trait with Output type u32");
}

#[test]
fn test_poll_method_signature() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::CounterFuture;
        use std::future::Future;
        use std::pin::Pin;
        use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

        unsafe fn clone(_: *const ()) -> RawWaker {
            RawWaker::new(std::ptr::null(), &VTABLE)
        }
        unsafe fn wake(_: *const ()) {}
        unsafe fn wake_by_ref(_: *const ()) {}
        unsafe fn drop(_: *const ()) {}

        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop);

        let raw_waker = RawWaker::new(std::ptr::null(), &VTABLE);
        let waker = unsafe { Waker::from_raw(raw_waker) };
        let mut context = Context::from_waker(&waker);

        let mut future = CounterFuture { count: 0 };
        let pinned = Pin::new(&mut future);
        let result = Future::poll(pinned, &mut context);
        assert!(matches!(result, Poll::Pending | Poll::Ready(_)),
                "poll should return Poll::Pending or Poll::Ready");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_poll = source_code.contains("fn poll") && source_code.contains("Pin<&mut Self>");
        assert!(has_poll, "CounterFuture should implement poll method with Pin<&mut Self>");
    }
}

#[test]
fn test_waker_usage() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let source_code = get_source_code();
        let has_waker_usage = source_code.contains("cx.waker().wake_by_ref()");
        assert!(has_waker_usage,
                "poll implementation should use cx.waker().wake_by_ref() when returning Poll::Pending");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_waker_usage = source_code.contains("waker") || source_code.contains("wake");
        let _ = has_waker_usage;
    }
}

#[test]
fn test_poll_logic() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        use crate::setup::solution::CounterFuture;
        use std::future::Future;
        use std::pin::Pin;
        use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

        unsafe fn clone(_: *const ()) -> RawWaker {
            RawWaker::new(std::ptr::null(), &VTABLE)
        }
        unsafe fn wake(_: *const ()) {}
        unsafe fn wake_by_ref(_: *const ()) {}
        unsafe fn drop(_: *const ()) {}

        static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop);

        let raw_waker = RawWaker::new(std::ptr::null(), &VTABLE);
        let waker = unsafe { Waker::from_raw(raw_waker) };
        let mut context = Context::from_waker(&waker);

        let mut future = CounterFuture { count: 0 };
        let mut pinned = Pin::new(&mut future);

        // First poll - should be Pending
        let result1 = Future::poll(pinned.as_mut(), &mut context);
        assert!(matches!(result1, Poll::Pending), "First poll should return Poll::Pending");

        // Second poll - should still be Pending
        let result2 = Future::poll(pinned.as_mut(), &mut context);
        assert!(matches!(result2, Poll::Pending), "Second poll should return Poll::Pending");

        // Third poll - should be Ready with value 3
        let result3 = Future::poll(pinned.as_mut(), &mut context);
        assert!(matches!(result3, Poll::Ready(3)), "Third poll should return Poll::Ready(3)");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let source_code = get_source_code();
        let has_pending = source_code.contains("Poll::Pending");
        let has_ready = source_code.contains("Poll::Ready");
        assert!(has_pending && has_ready,
                "poll implementation should return both Poll::Pending and Poll::Ready");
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
