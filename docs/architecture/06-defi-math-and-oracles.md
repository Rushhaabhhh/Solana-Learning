# DeFi Mathematics, Invariants & Oracle Guardrails on Solana

DeFi smart contracts on Solana handle real value using **deterministic integer math** (floating point `f32`/`f64` is strongly discouraged on-chain due to non-exact binary representation and high eBPF CU costs).

---

## 1. Golden Rules of On-Chain DeFi Math

1. **Widen Before Multiplying:** Always cast `u64` operands to `u128` before multiplying (`(a as u128) * (b as u128) / (c as u128)`), then convert back with `u64::try_from(...)`.
2. **Checked Arithmetic Everywhere:** Use `checked_add`, `checked_sub`, `checked_mul`, `checked_div` — never rely on silent wrapping in release builds!
3. **Round in Favor of the Protocol:**
   - **Round DOWN (`floor`)** when computing tokens **leaving** the pool (swap outputs, LP redemptions, reward claims, borrow limits).
   - **Round UP (`ceil`)** when computing tokens **entering** the pool (required deposits, fees, debt accrual, repayment amounts).
   - Violating rounding direction lets an attacker loop 1-lamport deposits/withdrawals to drain a vault (demonstrated as Exploit #6 in Track 07!).

---

## 2. PDA Escrow Vault Architecture

```mermaid
sequenceDiagram
    participant Maker
    participant Program as Escrow Program
    participant Vault as PDA Vault (Mint A)
    participant Taker

    Maker->>Program: make(offer_a, want_b)
    Program->>Vault: Create PDA Vault + Transfer offer_a from Maker
    Taker->>Program: take()
    Program->>Maker: Transfer want_b from Taker -> Maker
    Program->>Taker: invoke_signed(PDA Vault -> Taker: offer_a)
    Program->>Maker: Close Escrow State + Refund Rent SOL
```

---

## 3. Constant-Product AMM ($x \cdot y = k$)

Given pool reserves $(x, y)$, input amount $\Delta x$, and swap fee $f$ (e.g., $f = 30\text{ bps} = 0.003$):

$$\Delta x_{\text{net}} = \left\lfloor \Delta x \cdot \frac{10\,000 - f_{\text{bps}}}{10\,000} \right\rfloor, \qquad \Delta y = \left\lfloor \frac{y \cdot \Delta x_{\text{net}}}{x + \Delta x_{\text{net}}} \right\rfloor$$

### Key Security Invariants
- **$k$-Monotonicity:** After every swap, $(x + \Delta x)(y - \Delta y) \ge x \cdot y$ (strictly greater when fees are retained in the pool).
- **Slippage Protection:** Every swap instruction MUST accept `min_amount_out: u64` and revert if $\Delta y < \text{min\_amount\_out}$ (protecting against sandwich / MEV attacks).
- **First-Depositor Inflation Defense:** On the very first liquidity deposit, mint `MINIMUM_LIQUIDITY` (e.g., `1_000` shares) permanently locked to a burn address (`initial_lp = floor(sqrt(x * y)) - MINIMUM_LIQUIDITY`), preventing the classic share-price donation attack!

---

## 4. $O(1)$ Staking Reward Accumulator

Naively iterating over every staker whenever rewards arrive fails on Solana once a pool exceeds a few dozen users (exceeds 1.4M CU and 64-account limits). Instead, production staking pools use the **Synthetix accumulator**:

$$R_{\text{per\_token}}(t) = R_{\text{per\_token}}(t_0) + \left\lfloor \frac{(t - t_0) \cdot \text{reward\_rate} \cdot 10^{18}}{\text{total\_staked}} \right\rfloor$$

Each user stores `user_reward_per_token_paid`. On any stake, unstake, or claim, their earned delta is computed in **$O(1)$ time**:

$$\Delta\text{earned}_u = \left\lfloor \frac{\text{staked}_u \cdot (R_{\text{per\_token}} - R_{\text{paid}, u})}{10^{18}} \right\rfloor$$

---

## 5. Over-Collateralized Lending & Liquidations

- **Kinked Utilization Model:** Let $U = \text{TotalBorrows} / \text{TotalDeposits}$. Borrow APR rises gently up to an optimal kink (e.g., $U_{\text{opt}} = 80\%$) and spikes steeply above $80\%$ to incentivize repayments and fresh deposits.
- **Health Factor:**
  $$HF = \frac{\text{CollateralValue} \cdot \text{LiquidationThreshold}}{\text{DebtValue}}$$
  - $HF \ge 1.0$ (`10_000` bps): Healthy position.
  - $HF < 1.0$: Eligible for permissionless **liquidation**, where a liquidator repays part of the debt and seizes collateral worth `repaid_value * (1 + liquidation_bonus)`.

---

## 6. Oracle Guardrails (Pyth / Switchboard)

Never consume a raw oracle price blindly! Always enforce three checks:
1. **Staleness Check:** `current_unix_ts - feed.publish_time <= max_age_secs` (reject halted/stale feeds).
2. **Confidence Interval Check:** `feed.confidence / feed.price <= max_conf_bps` (reject wide uncertainty spikes during extreme volatility).
3. **TWAP Deviation Check:** `|feed.price - feed.ema_price| / feed.ema_price <= max_deviation_bps` (detect flash-manipulation or bad prints).

---

## 7. Hands-On Code

All five DeFi modules are implemented and tested in [`06-defi-protocols`](../../06-defi-protocols/README.md).
