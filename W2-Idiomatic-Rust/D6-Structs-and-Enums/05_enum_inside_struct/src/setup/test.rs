use super::*;

#[cfg(all(feature = "solution", solution_exists))]
use crate::setup::solution::*;

#[cfg(not(all(feature = "solution", solution_exists)))]
use crate::*;

#[test]
fn test_create_order_with_status_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    let order = solution::create_order_with_status(1001, solution::OrderStatus::Pending);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let order = create_order_with_status(1001, OrderStatus::Pending);

    assert_eq!(order.order_id, 1001);
    #[cfg(all(feature = "solution", solution_exists))]
    assert_eq!(order.status, solution::OrderStatus::Pending);
    #[cfg(not(all(feature = "solution", solution_exists)))]
    assert!(matches!(order.status, OrderStatus::Pending));
}

#[test]
fn test_update_order_status_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let mut order = solution::create_order_with_status(1002, solution::OrderStatus::Pending);
        solution::update_order_status(&mut order, solution::OrderStatus::Processing);
        assert_eq!(order.status, solution::OrderStatus::Processing);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let mut order = create_order_with_status(1002, OrderStatus::Pending);
        update_order_status(&mut order, OrderStatus::Processing);
        assert!(matches!(order.status, OrderStatus::Processing));
    }
}

#[test]
fn test_filter_orders_by_status_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let orders = vec![
            solution::create_order_with_status(1001, solution::OrderStatus::Pending),
            solution::create_order_with_status(1002, solution::OrderStatus::Processing),
            solution::create_order_with_status(1003, solution::OrderStatus::Pending),
            solution::create_order_with_status(1004, solution::OrderStatus::Delivered),
        ];
        let pending_ids = solution::filter_orders_by_status(&orders, solution::OrderStatus::Pending);
        assert_eq!(pending_ids, vec![1001, 1003]);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let orders = vec![
            create_order_with_status(1001, OrderStatus::Pending),
            create_order_with_status(1002, OrderStatus::Processing),
            create_order_with_status(1003, OrderStatus::Pending),
            create_order_with_status(1004, OrderStatus::Delivered),
        ];
        let pending_ids = filter_orders_by_status(&orders, OrderStatus::Pending);
        assert_eq!(pending_ids, vec![1001, 1003]);
    }
}

#[test]
fn test_batch_process_orders_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let mut orders = vec![
            solution::create_order_with_status(2001, solution::OrderStatus::Pending),
            solution::create_order_with_status(2002, solution::OrderStatus::Processing),
            solution::create_order_with_status(2003, solution::OrderStatus::Pending),
        ];
        let updated_count = solution::batch_process_orders(&mut orders);
        assert_eq!(updated_count, 2);
        assert_eq!(orders[0].status, solution::OrderStatus::Processing);
        assert_eq!(orders[1].status, solution::OrderStatus::Processing);
        assert_eq!(orders[2].status, solution::OrderStatus::Processing);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let mut orders = vec![
            create_order_with_status(2001, OrderStatus::Pending),
            create_order_with_status(2002, OrderStatus::Processing),
            create_order_with_status(2003, OrderStatus::Pending),
        ];
        let updated_count = batch_process_orders(&mut orders);
        assert_eq!(updated_count, 2);
        assert!(matches!(orders[0].status, OrderStatus::Processing));
        assert!(matches!(orders[1].status, OrderStatus::Processing));
        assert!(matches!(orders[2].status, OrderStatus::Processing));
    }
}

#[test]
fn test_create_order_uses_struct_construction() {
    #[cfg(all(feature = "solution", solution_exists))]
    let order = solution::create_order_with_status(5001, solution::OrderStatus::Shipped);

    #[cfg(not(all(feature = "solution", solution_exists)))]
    let order = create_order_with_status(5001, OrderStatus::Shipped);

    assert_eq!(order.order_id, 5001);
    #[cfg(all(feature = "solution", solution_exists))]
    assert_eq!(order.status, solution::OrderStatus::Shipped);
    #[cfg(not(all(feature = "solution", solution_exists)))]
    assert!(matches!(order.status, OrderStatus::Shipped));
}

#[test]
fn test_update_order_uses_field_assignment() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let mut order = solution::create_order_with_status(6001, solution::OrderStatus::Pending);
        solution::update_order_status(&mut order, solution::OrderStatus::Delivered);
        assert_eq!(order.status, solution::OrderStatus::Delivered);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let mut order = create_order_with_status(6001, OrderStatus::Pending);
        update_order_status(&mut order, OrderStatus::Delivered);
        assert!(matches!(order.status, OrderStatus::Delivered));
    }
}