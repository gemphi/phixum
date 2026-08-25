use super::*;
use crate::{InstrumentId, OrderSide};

#[test]
fn order_type_helpers_work() {
    assert!(OrderType::Limit.is_limit());
    assert!(OrderType::Market.is_market());
}

#[test]
fn order_status_helpers_work() {
    assert!(OrderStatus::Submitted.is_active());
    assert!(OrderStatus::Filled.is_complete());
    assert!(OrderStatus::PartiallyFilled.is_filled());
}

#[test]
fn order_request_validation_works() {
    let order = OrderRequest::market(InstrumentId::from("BTC-PERPETUAL"), OrderSide::Buy, 1.0, 10);
    assert!(order.is_valid());
}

#[test]
fn order_amendment_tracks_changes() {
    let amendment = OrderAmendment::new(uuid::Uuid::new_v4()).with_price(100.0);
    assert!(amendment.has_changes());
}

#[test]
fn order_cancellation_stores_id() {
    let id = uuid::Uuid::new_v4();
    assert_eq!(OrderCancellation::new(id).client_order_id, id);
}
