use core_primitives::Pubkey;
use defi_protocols::{AmmPool, LendingPool, OracleGuardrails, PriceFeed};

#[test]
fn validated_oracle_quote_keeps_pool_and_collateral_invariants() {
    let mut market = AmmPool::new(30);
    let user = Pubkey::from_seed_label("provider");
    market.add_liquidity(user, 800_000, 800_000).unwrap();
    let previous_k = market.invariant_k();
    market.swap_a_for_b(10_000, 9_000).unwrap();
    assert!(market.invariant_k() >= previous_k);
    let guard = OracleGuardrails {
        max_age_secs: 60,
        max_conf_bps: 200,
        max_deviation_bps: 500,
    };
    let price = guard
        .validate(
            &PriceFeed {
                price_e6: 1_000_000,
                ema_price_e6: 1_000_000,
                confidence_e6: 1000,
                publish_time: 40,
            },
            50,
        )
        .unwrap();
    let mut lending = LendingPool::new(7000, 8000, 500, 10_000);
    lending.deposit_collateral(user, 1000).unwrap();
    lending.borrow(user, 500, price).unwrap();
    assert!(lending.health_factor_bps(&user, price) > 10_000);
}
