//! `#[repr(C)]` Zero-Copy Orderbook Account Layout.
//!
//! Demonstrates why high-throughput Solana programs (Phoenix, OpenBook, Drift) use
//! `#[repr(C)]` zero-copy accounts instead of Borsh:
//! - Solana's eBPF stack frame limit is **4,096 bytes**.
//! - A 64-order page occupies `64 * 56 + 16 = 3,600 bytes` (and a 256-order page occupies
//!   `>14 KB` — impossible to copy onto the stack!).
//! - With fixed-offset byte-slice accessors matching `#[repr(C)]`, reading or inserting a
//!   single order touches only 56 bytes in-place with **0 heap allocations**.

use core_primitives::Pubkey;
use std::mem::{align_of, size_of};

pub const MAX_ORDERS_PER_PAGE: usize = 64;
pub const ORDER_BOOK_HEADER_BYTES: usize = 16; // 8-byte discriminator + u32 count + u32 reserved
pub const LIMIT_ORDER_BYTES: usize = 56; // 32 (owner) + 8 (price) + 8 (qty) + 1 (side) + 7 (padding)
pub const ORDER_BOOK_PAGE_BYTES: usize =
    ORDER_BOOK_HEADER_BYTES + MAX_ORDERS_PER_PAGE * LIMIT_ORDER_BYTES;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Bid = 0,
    Ask = 1,
}

/// Fixed-size `#[repr(C)]` order struct with explicit padding to 8-byte alignment (56 bytes total).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimitOrder {
    pub owner: [u8; 32],
    pub price: u64,
    pub quantity: u64,
    pub side: u8,
    pub _padding: [u8; 7],
}

impl LimitOrder {
    pub const fn new(owner: Pubkey, price: u64, quantity: u64, side: Side) -> Self {
        Self {
            owner: owner.0,
            price,
            quantity,
            side: side as u8,
            _padding: [0u8; 7],
        }
    }

    pub fn write_to_slot(&self, slot: &mut [u8]) {
        debug_assert_eq!(slot.len(), LIMIT_ORDER_BYTES);
        slot[0..32].copy_from_slice(&self.owner);
        slot[32..40].copy_from_slice(&self.price.to_le_bytes());
        slot[40..48].copy_from_slice(&self.quantity.to_le_bytes());
        slot[48] = self.side;
        slot[49..56].fill(0);
    }

    pub fn read_from_slot(slot: &[u8]) -> Self {
        debug_assert_eq!(slot.len(), LIMIT_ORDER_BYTES);
        let mut owner = [0u8; 32];
        owner.copy_from_slice(&slot[0..32]);
        let price = u64::from_le_bytes(slot[32..40].try_into().unwrap());
        let quantity = u64::from_le_bytes(slot[40..48].try_into().unwrap());
        let side = slot[48];
        Self {
            owner,
            price,
            quantity,
            side,
            _padding: [0u8; 7],
        }
    }
}

/// Zero-copy view borrowing directly over an account's raw byte buffer (`&mut [u8]`).
/// Operates completely in-place with zero heap allocations.
pub struct OrderBookPage<'a> {
    buffer: &'a mut [u8],
}

impl<'a> OrderBookPage<'a> {
    pub fn bind(buffer: &'a mut [u8]) -> Result<Self, &'static str> {
        if buffer.len() < ORDER_BOOK_PAGE_BYTES {
            return Err("Account buffer smaller than ORDER_BOOK_PAGE_BYTES");
        }
        Ok(Self { buffer })
    }

    pub fn count(&self) -> usize {
        u32::from_le_bytes(self.buffer[8..12].try_into().unwrap()) as usize
    }

    fn set_count(&mut self, count: usize) {
        self.buffer[8..12].copy_from_slice(&(count as u32).to_le_bytes());
    }

    pub fn push_order(&mut self, order: LimitOrder) -> Result<usize, &'static str> {
        let idx = self.count();
        if idx >= MAX_ORDERS_PER_PAGE {
            return Err("OrderBookPage is full");
        }
        let start = ORDER_BOOK_HEADER_BYTES + idx * LIMIT_ORDER_BYTES;
        order.write_to_slot(&mut self.buffer[start..start + LIMIT_ORDER_BYTES]);
        self.set_count(idx + 1);
        Ok(idx)
    }

    pub fn get_order(&self, idx: usize) -> Option<LimitOrder> {
        if idx >= self.count() {
            return None;
        }
        let start = ORDER_BOOK_HEADER_BYTES + idx * LIMIT_ORDER_BYTES;
        Some(LimitOrder::read_from_slot(
            &self.buffer[start..start + LIMIT_ORDER_BYTES],
        ))
    }

    /// Finds the highest bid price in-place without deserializing the full page.
    pub fn best_bid(&self) -> Option<LimitOrder> {
        let mut best: Option<LimitOrder> = None;
        for i in 0..self.count() {
            if let Some(o) = self.get_order(i) {
                if o.side == Side::Bid as u8 && best.map(|b| o.price > b.price).unwrap_or(true) {
                    best = Some(o);
                }
            }
        }
        best
    }
}

pub const fn verify_repr_c_layout() -> bool {
    size_of::<LimitOrder>() == LIMIT_ORDER_BYTES && align_of::<LimitOrder>() == 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_repr_c_alignment_and_operates_in_place_on_raw_account_bytes() {
        assert!(verify_repr_c_layout());

        let mut raw_account_data = vec![0u8; ORDER_BOOK_PAGE_BYTES];
        let alice = Pubkey::from_seed_label("alice");
        let bob = Pubkey::from_seed_label("bob");

        let mut page = OrderBookPage::bind(&mut raw_account_data).unwrap();
        page.push_order(LimitOrder::new(alice, 148_500_000, 10, Side::Bid))
            .unwrap();
        page.push_order(LimitOrder::new(bob, 150_250_000, 5, Side::Bid))
            .unwrap();
        page.push_order(LimitOrder::new(alice, 151_000_000, 8, Side::Ask))
            .unwrap();

        assert_eq!(page.count(), 3);
        let top = page.best_bid().unwrap();
        assert_eq!(top.owner, bob.0);
        assert_eq!(top.price, 150_250_000);
    }
}
