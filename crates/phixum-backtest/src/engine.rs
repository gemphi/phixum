use crate::matching_sim::{LatencyModel, SimulatedMatch, SlippageModel};
use phixum_common::TestClock;
use phixum_core::Currency;
use phixum_model::{InstrumentId, OrderRequest, OrderSide};
use phixum_portfolio::{Account, Position};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Historical tick for backtesting.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoricalTick {
    pub instrument_id: InstrumentId,
    pub bid: f64,
    pub ask: f64,
    pub timestamp_ns: u64,
}

/// Backtesting run performance summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacktestResult {
    pub initial_cash: f64,
    pub final_equity: f64,
    pub total_pnl: f64,
    pub fills_count: usize,
    pub orders_submitted: usize,
}

/// Event-driven historical backtesting engine.
pub struct BacktestEngine {
    clock: TestClock,
    account: Account,
    positions: HashMap<InstrumentId, Position>,
    pending_orders: Vec<OrderRequest>,
    fills_count: usize,
    orders_submitted: usize,
    latency_model: LatencyModel,
    slippage_model: SlippageModel,
}

impl BacktestEngine {
    pub fn new(initial_cash: f64) -> Self {
        let mut account = Account::new("BACKTEST-ACCOUNT");
        account.deposit(Currency::usd(), initial_cash);
        Self {
            clock: TestClock::new(0),
            account,
            positions: HashMap::new(),
            pending_orders: Vec::new(),
            fills_count: 0,
            orders_submitted: 0,
            latency_model: LatencyModel::fixed_nanos(1_000_000), // 1ms default
            slippage_model: SlippageModel::fixed_bps(1.0),       // 1 bps default
        }
    }

    pub fn latency_model(&self) -> &LatencyModel {
        &self.latency_model
    }

    pub fn slippage_model(&self) -> &SlippageModel {
        &self.slippage_model
    }

    pub fn submit_order(&mut self, order: OrderRequest) {
        self.orders_submitted += 1;
        self.pending_orders.push(order);
    }

    pub fn run(&mut self, ticks: Vec<HistoricalTick>) -> BacktestResult {
        let initial_cash = self.account.get_balance(&Currency::usd());
        let mut last_prices: HashMap<InstrumentId, f64> = HashMap::new();

        for tick in ticks {
            self.clock.set_time(tick.timestamp_ns);
            last_prices.insert(tick.instrument_id.clone(), (tick.bid + tick.ask) / 2.0);

            // Check if pending orders fill
            let mut remaining = Vec::new();
            for order in self.pending_orders.drain(..) {
                let fill = match order.side {
                    OrderSide::Buy => {
                        let limit_price = order.price.unwrap_or(tick.ask);
                        if tick.ask <= limit_price {
                            let exec_price = self.slippage_model.apply(tick.ask, true);
                            Some(SimulatedMatch {
                                price: exec_price,
                                quantity: order.quantity,
                            })
                        } else {
                            None
                        }
                    }
                    OrderSide::Sell => {
                        let limit_price = order.price.unwrap_or(tick.bid);
                        if tick.bid >= limit_price {
                            let exec_price = self.slippage_model.apply(tick.bid, false);
                            Some(SimulatedMatch {
                                price: exec_price,
                                quantity: order.quantity,
                            })
                        } else {
                            None
                        }
                    }
                };

                if let Some(m) = fill {
                    self.fills_count += 1;
                    let signed_qty = if order.side == OrderSide::Buy {
                        m.quantity
                    } else {
                        -m.quantity
                    };
                    let cost = signed_qty * m.price;
                    let _ = self.account.withdraw(&Currency::usd(), cost);

                    let pos = self
                        .positions
                        .entry(order.instrument_id.clone())
                        .or_insert_with(|| Position::new(order.instrument_id.clone()));
                    pos.apply_fill(signed_qty, m.price);
                } else {
                    remaining.push(order);
                }
            }
            self.pending_orders = remaining;
        }

        let mut position_value = 0.0;
        for (inst, pos) in &self.positions {
            if let Some(&price) = last_prices.get(inst) {
                position_value += pos.quantity * price;
            }
        }

        let cash = self.account.get_balance(&Currency::usd());
        let final_equity = cash + position_value;

        BacktestResult {
            initial_cash,
            final_equity,
            total_pnl: final_equity - initial_cash,
            fills_count: self.fills_count,
            orders_submitted: self.orders_submitted,
        }
    }
}
