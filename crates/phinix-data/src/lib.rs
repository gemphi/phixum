//! phixum-data — High-performance L2/L3 order book depth engine and multi-resolution bar aggregators (time, tick, volume).

pub mod orderbook;
pub mod bar_aggregator;

pub use orderbook::{OrderBookL2, BookLevel, BestBidAsk};
pub use bar_aggregator::{BarAggregator, Bar, BarType};

#[cfg(test)]
mod tests {
    use super::*;
    use phixum_model::InstrumentId;

    #[test]
    fn test_orderbook_l2_depth() {
        let inst = InstrumentId::new("BTC-PERPETUAL".to_string());
        let mut book = OrderBookL2::new(inst);


        book.update_bid(65000.0, 1.5);
        book.update_bid(64950.0, 3.0);
        book.update_ask(65010.0, 2.0);
        book.update_ask(65050.0, 4.0);

        let bbo = book.best_bid_ask().expect("valid bbo");
        assert_eq!(bbo.best_bid, 65000.0);
        assert_eq!(bbo.best_bid_size, 1.5);
        assert_eq!(bbo.best_ask, 65010.0);
        assert_eq!(bbo.best_ask_size, 2.0);
        assert_eq!(bbo.mid_price(), 65005.0);

        // Delete best bid level
        book.update_bid(65000.0, 0.0);
        let bbo_new = book.best_bid_ask().expect("valid bbo");
        assert_eq!(bbo_new.best_bid, 64950.0);
    }

    #[test]
    fn test_tick_bar_aggregation() {
        let mut agg = BarAggregator::new(BarType::Tick { count: 3 });
        assert_eq!(agg.add_tick(100.0, 1.0, 1000), None);
        assert_eq!(agg.add_tick(105.0, 2.0, 2000), None);
        let bar = agg.add_tick(98.0, 1.5, 3000).expect("bar closed");

        assert_eq!(bar.open, 100.0);
        assert_eq!(bar.high, 105.0);
        assert_eq!(bar.low, 98.0);
        assert_eq!(bar.close, 98.0);
        assert_eq!(bar.volume, 4.5);
    }
}
