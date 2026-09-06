//! Pyth / Switchboard-Style Oracle Guardrails.
//!
//! Protects DeFi protocols against stale feeds, volatility confidence blowouts, and
//! flash-manipulation spikes by checking:
//! 1. Positive price (`price > 0`)
//! 2. Staleness (`now - publish_time <= max_age_secs`)
//! 3. Confidence interval ratio (`confidence / price <= max_conf_bps`)
//! 4. Spot-vs-EMA/TWAP deviation (`|price - ema_price| / ema_price <= max_deviation_bps`)

use crate::math::DefiError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PriceFeed {
    /// Spot price scaled by `1e6` (e.g. `$150.00` = `150_000_000`).
    pub price_e6: i64,
    /// One-standard-deviation confidence interval scaled by `1e6`.
    pub confidence_e6: u64,
    /// Exponential Moving Average / TWAP reference price scaled by `1e6`.
    pub ema_price_e6: i64,
    pub publish_time: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OracleGuardrails {
    pub max_age_secs: i64,
    pub max_conf_bps: u64,
    pub max_deviation_bps: u64,
}

impl OracleGuardrails {
    pub fn validate(&self, feed: &PriceFeed, current_ts: i64) -> Result<u64, DefiError> {
        if feed.price_e6 <= 0 || feed.ema_price_e6 <= 0 {
            return Err(DefiError::OracleInvalidPrice);
        }

        let age = current_ts.saturating_sub(feed.publish_time);
        if age < 0 || age > self.max_age_secs {
            return Err(DefiError::OracleStale {
                age_secs: age,
                max_age_secs: self.max_age_secs,
            });
        }

        let price = feed.price_e6 as u64;
        let ema = feed.ema_price_e6 as u64;

        let conf_bps = ((feed.confidence_e6 as u128) * 10_000)
            .div_ceil(price as u128)
            .min(u64::MAX as u128) as u64;
        if conf_bps > self.max_conf_bps {
            return Err(DefiError::OracleConfidenceTooWide {
                conf_bps,
                max_conf_bps: self.max_conf_bps,
            });
        }

        let diff = price.abs_diff(ema);
        let dev_bps = ((diff as u128) * 10_000)
            .div_ceil(ema as u128)
            .min(u64::MAX as u128) as u64;
        if dev_bps > self.max_deviation_bps {
            return Err(DefiError::OraclePriceDeviation {
                dev_bps,
                max_dev_bps: self.max_deviation_bps,
            });
        }

        Ok(price)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_healthy_feed_and_rejects_stale_wide_conf_and_manipulated_feeds() {
        let guard = OracleGuardrails {
            max_age_secs: 30,
            max_conf_bps: 100,      // 1.00%
            max_deviation_bps: 500, // 5.00%
        };
        let now = 1_750_000_100;

        let healthy = PriceFeed {
            price_e6: 150_000_000,
            confidence_e6: 300_000, // 0.20%
            ema_price_e6: 149_000_000,
            publish_time: now - 5,
        };
        assert_eq!(guard.validate(&healthy, now).unwrap(), 150_000_000);

        let stale = PriceFeed {
            publish_time: now - 60,
            ..healthy
        };
        assert!(matches!(
            guard.validate(&stale, now),
            Err(DefiError::OracleStale { .. })
        ));

        let wide_conf = PriceFeed {
            confidence_e6: 5_000_000, // 3.33% > 1.00%
            ..healthy
        };
        assert!(matches!(
            guard.validate(&wide_conf, now),
            Err(DefiError::OracleConfidenceTooWide { .. })
        ));

        let flash_spike = PriceFeed {
            price_e6: 180_000_000, // +20.8% above EMA
            ..healthy
        };
        assert!(matches!(
            guard.validate(&flash_spike, now),
            Err(DefiError::OraclePriceDeviation { .. })
        ));
    }
}
