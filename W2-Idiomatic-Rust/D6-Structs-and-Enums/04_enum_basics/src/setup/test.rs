use super::*;

#[cfg(all(feature = "solution", solution_exists))]
use crate::setup::solution::*;

#[cfg(not(all(feature = "solution", solution_exists)))]
use crate::*;

#[test]
fn test_process_order_status_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        assert!(solution::process_order_status(solution::OrderStatus::Pending).contains("pending"));
        assert!(solution::process_order_status(solution::OrderStatus::Processing).contains("process"));
        assert!(solution::process_order_status(solution::OrderStatus::Shipped).contains("shipped"));
        assert!(solution::process_order_status(solution::OrderStatus::Delivered).contains("delivered"));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        assert!(process_order_status(OrderStatus::Pending).to_lowercase().contains("pending"));
        assert!(process_order_status(OrderStatus::Processing).to_lowercase().contains("process"));
        assert!(process_order_status(OrderStatus::Shipped).to_lowercase().contains("shipped"));
        assert!(process_order_status(OrderStatus::Delivered).to_lowercase().contains("delivered"));
    }
}

#[test]
fn test_categorize_status_type_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        assert_eq!(solution::categorize_status_type(&solution::OrderStatus::Pending), "active");
        assert_eq!(solution::categorize_status_type(&solution::OrderStatus::Processing), "active");
        assert_eq!(solution::categorize_status_type(&solution::OrderStatus::Shipped), "in_transit");
        assert_eq!(solution::categorize_status_type(&solution::OrderStatus::Delivered), "complete");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        assert_eq!(categorize_status_type(&OrderStatus::Pending), "active");
        assert_eq!(categorize_status_type(&OrderStatus::Processing), "active");
        assert_eq!(categorize_status_type(&OrderStatus::Shipped), "in_transit");
        assert_eq!(categorize_status_type(&OrderStatus::Delivered), "complete");
    }
}

#[test]
fn test_check_status_transition_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        assert!(solution::check_status_transition(&solution::OrderStatus::Pending, &solution::OrderStatus::Processing));
        assert!(solution::check_status_transition(&solution::OrderStatus::Processing, &solution::OrderStatus::Shipped));
        assert!(solution::check_status_transition(&solution::OrderStatus::Shipped, &solution::OrderStatus::Delivered));

        assert!(!solution::check_status_transition(&solution::OrderStatus::Shipped, &solution::OrderStatus::Pending));
        assert!(!solution::check_status_transition(&solution::OrderStatus::Delivered, &solution::OrderStatus::Pending));
        assert!(!solution::check_status_transition(&solution::OrderStatus::Pending, &solution::OrderStatus::Shipped));
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        assert!(check_status_transition(&OrderStatus::Pending, &OrderStatus::Processing));
        assert!(check_status_transition(&OrderStatus::Processing, &OrderStatus::Shipped));
        assert!(check_status_transition(&OrderStatus::Shipped, &OrderStatus::Delivered));

        assert!(!check_status_transition(&OrderStatus::Shipped, &OrderStatus::Pending));
        assert!(!check_status_transition(&OrderStatus::Delivered, &OrderStatus::Pending));
        assert!(!check_status_transition(&OrderStatus::Pending, &OrderStatus::Shipped));
    }
}

#[test]
fn test_count_orders_by_status_functionality() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let orders = vec![
            solution::OrderStatus::Pending,
            solution::OrderStatus::Processing,
            solution::OrderStatus::Pending,
            solution::OrderStatus::Shipped,
            solution::OrderStatus::Delivered,
            solution::OrderStatus::Pending,
        ];
        let (pending, processing, shipped, delivered) = solution::count_orders_by_status(&orders);
        assert_eq!(pending, 3);
        assert_eq!(processing, 1);
        assert_eq!(shipped, 1);
        assert_eq!(delivered, 1);
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let orders = vec![
            OrderStatus::Pending,
            OrderStatus::Processing,
            OrderStatus::Pending,
            OrderStatus::Shipped,
            OrderStatus::Delivered,
            OrderStatus::Pending,
        ];
        let (pending, processing, shipped, delivered) = count_orders_by_status(&orders);
        assert_eq!(pending, 3);
        assert_eq!(processing, 1);
        assert_eq!(shipped, 1);
        assert_eq!(delivered, 1);
    }
}

#[test]
fn test_process_order_status_uses_match() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let status = solution::OrderStatus::Processing;
        let result = solution::process_order_status(status);
        assert!(!result.is_empty());
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let status = OrderStatus::Processing;
        let result = process_order_status(status);
        assert!(!result.is_empty());
    }
}

#[test]
fn test_categorize_status_type_uses_match_with_reference() {
    #[cfg(all(feature = "solution", solution_exists))]
    {
        let status = solution::OrderStatus::Shipped;
        let result = solution::categorize_status_type(&status);
        assert_eq!(result, "in_transit");
    }

    #[cfg(not(all(feature = "solution", solution_exists)))]
    {
        let status = OrderStatus::Shipped;
        let result = categorize_status_type(&status);
        assert_eq!(result, "in_transit");
    }
}