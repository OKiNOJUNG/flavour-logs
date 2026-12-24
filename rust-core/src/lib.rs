//! Flavour Logs — Rust / WebAssembly Core Engine
//!
//! Computes exact Flavour consumption, FEFO batch deductions, 25 kg drum conversions,
//! 20-set Kanchanaburi box counts, 30,000 L alcohol output, and 90-day reorder forecasts.
//!
//! Confirmed Factory Formulas:
//! - Set A (โรงงานสุรากระทิงแดง): GR 6.15, RI 6.15, HO 6.15, MA 3.00 kg (Total 21.45 kg)
//! - Set B (โรงงานสุรากาญจนสิงขร): GR 0.15, RI 0.15, HO 0.15, MA 0.15 kg (Total 0.60 kg)
//! - 1 Pair (Set A + Set B) = 22.05 kg Flavour = 30,000 L alcohol
//! - 1 Standard Order Lot = GR 2000, RI 2000, HO 2000, MA 1000 kg (Total 7000 kg = 280 drums @ 25 kg)
//! - Lead Time = ~90 days (3 months); trigger next PO immediately upon delivery of latest lot.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

pub const DRUM_WEIGHT_KG: f64 = 25.0;
pub const SETS_PER_BOX: f64 = 20.0;
pub const LITERS_PER_PAIR: f64 = 30_000.0;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RecipeRates {
    pub gr_a: f64,
    pub ri_a: f64,
    pub ho_a: f64,
    pub ma_a: f64,
    pub gr_b: f64,
    pub ri_b: f64,
    pub ho_b: f64,
    pub ma_b: f64,
}

impl Default for RecipeRates {
    fn default() -> Self {
        Self {
            gr_a: 6.15,
            ri_a: 6.15,
            ho_a: 6.15,
            ma_a: 3.00,
            gr_b: 0.15,
            ri_b: 0.15,
            ho_b: 0.15,
            ma_b: 0.15,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchLot {
    pub id: String,
    pub sku: String,
    pub remaining_kg: f64,
    pub expiry_epoch_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FefoAllocation {
    pub batch_id: String,
    pub deducted_kg: f64,
    pub remaining_after_kg: f64,
}

/// Core ABI Export 1: Calculate kg needed for a SKU given Set A and Set B quantities.
#[wasm_bindgen]
pub fn calc_needed_kg(set_a: f64, set_b: f64, rate_a: f64, rate_b: f64) -> f64 {
    let a = if set_a > 0.0 { set_a } else { 0.0 };
    let b = if set_b > 0.0 { set_b } else { 0.0 };
    a * rate_a + b * rate_b
}

/// Core ABI Export 2: Maximum whole sets producible from current SKU stock.
#[wasm_bindgen]
pub fn calc_max_sets(stock_kg: f64, rate_per_set: f64) -> i32 {
    if stock_kg <= 0.0 || rate_per_set <= 0.0 {
        return 0;
    }
    let v = (stock_kg / rate_per_set).floor().clamp(0.0, 1_000_000.0);
    v as i32
}

/// Core ABI Export 3: Bottleneck pairs across all 4 Flavour SKUs.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn calc_bottleneck_pairs(
    gr_kg: f64,
    ri_kg: f64,
    ho_kg: f64,
    ma_kg: f64,
    gr_pair: f64,
    ri_pair: f64,
    ho_pair: f64,
    ma_pair: f64,
) -> i32 {
    let p_gr = calc_max_sets(gr_kg, gr_pair);
    let p_ri = calc_max_sets(ri_kg, ri_pair);
    let p_ho = calc_max_sets(ho_kg, ho_pair);
    let p_ma = calc_max_sets(ma_kg, ma_pair);
    p_gr.min(p_ri).min(p_ho).min(p_ma)
}

/// Core ABI Export 4: Total alcohol liters produced from completed A+B pairs.
#[wasm_bindgen]
pub fn calc_alcohol_liters(completed_pairs: f64) -> f64 {
    if completed_pairs <= 0.0 {
        0.0
    } else {
        completed_pairs * LITERS_PER_PAIR
    }
}

/// Core ABI Export 5: Convert kg to 25 kg drums.
#[wasm_bindgen]
pub fn calc_drums(kg: f64) -> f64 {
    if kg <= 0.0 {
        0.0
    } else {
        kg / DRUM_WEIGHT_KG
    }
}

/// Core ABI Export 6: Shipping boxes required for Set B (20 sets/box, rounded up).
#[wasm_bindgen]
pub fn calc_boxes_ceil(set_b_count: f64) -> i32 {
    if set_b_count <= 0.0 {
        return 0;
    }
    (set_b_count / SETS_PER_BOX).ceil().clamp(0.0, 1_000_000.0) as i32
}

/// Core ABI Export 7: Estimated coverage days remaining given bottleneck pairs & daily pair burn.
#[wasm_bindgen]
pub fn calc_days_remaining(bottleneck_pairs: f64, daily_pair_rate: f64) -> i32 {
    if bottleneck_pairs <= 0.0 {
        return 0;
    }
    if daily_pair_rate <= 0.0 {
        return 9999;
    }
    (bottleneck_pairs / daily_pair_rate)
        .floor()
        .clamp(0.0, 9999.0) as i32
}

/// Core ABI Export 8: Compute maximum Set A possible AFTER reserving Flavour for returned Set B count.
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn calc_max_set_a_after_b(
    gr_kg: f64,
    ri_kg: f64,
    ho_kg: f64,
    ma_kg: f64,
    set_b: f64,
    gr_a: f64,
    ri_a: f64,
    ho_a: f64,
    ma_a: f64,
    gr_b: f64,
    ri_b: f64,
    ho_b: f64,
    ma_b: f64,
) -> i32 {
    let b = if set_b > 0.0 { set_b } else { 0.0 };
    let rem_gr = (gr_kg - b * gr_b).max(0.0);
    let rem_ri = (ri_kg - b * ri_b).max(0.0);
    let rem_ho = (ho_kg - b * ho_b).max(0.0);
    let rem_ma = (ma_kg - b * ma_b).max(0.0);
    calc_max_sets(rem_gr, gr_a)
        .min(calc_max_sets(rem_ri, ri_a))
        .min(calc_max_sets(rem_ho, ho_a))
        .min(calc_max_sets(rem_ma, ma_a))
}

/// FEFO (First-Expired, First-Out) stock allocation across available batches of a single SKU.
pub fn allocate_fefo(batches: &[BatchLot], sku: &str, required_kg: f64) -> Result<Vec<FefoAllocation>, String> {
    if required_kg <= 0.0 {
        return Ok(Vec::new());
    }
    let mut candidates: Vec<&BatchLot> = batches
        .iter()
        .filter(|b| b.sku == sku && b.remaining_kg > 1e-6)
        .collect();
    candidates.sort_by_key(|b| b.expiry_epoch_days);

    let mut remaining_need = required_kg;
    let mut allocations = Vec::new();

    for batch in candidates {
        if remaining_need <= 1e-6 {
            break;
        }
        let take = batch.remaining_kg.min(remaining_need);
        let after = (batch.remaining_kg - take).max(0.0);
        allocations.push(FefoAllocation {
            batch_id: batch.id.clone(),
            deducted_kg: (take * 1000.0).round() / 1000.0,
            remaining_after_kg: (after * 1000.0).round() / 1000.0,
        });
        remaining_need -= take;
    }

    if remaining_need > 1e-4 {
        return Err(format!(
            "Insufficient stock for {}: short by {:.2} kg",
            sku, remaining_need
        ));
    }

    Ok(allocations)
}

/// JS-callable FEFO allocator via serde-wasm-bindgen.
#[wasm_bindgen]
pub fn allocate_fefo_js(batches_js: JsValue, sku: &str, required_kg: f64) -> Result<JsValue, JsValue> {
    let batches: Vec<BatchLot> = serde_wasm_bindgen::from_value(batches_js)
        .map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = allocate_fefo(&batches, sku, required_kg)
        .map_err(|e| JsValue::from_str(&e))?;
    serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_one_full_lot_yields_317_pairs() {
        let r = RecipeRates::default();
        let pairs = calc_bottleneck_pairs(
            2000.0,
            2000.0,
            2000.0,
            1000.0,
            r.gr_a + r.gr_b,
            r.ri_a + r.ri_b,
            r.ho_a + r.ho_b,
            r.ma_a + r.ma_b,
        );
        assert_eq!(pairs, 317);
        assert_eq!(calc_alcohol_liters(315.0), 9_450_000.0);
        assert_eq!(calc_boxes_ceil(315.0), 16);
        assert!((calc_drums(7000.0) - 280.0).abs() < 1e-9);
    }

    #[test]
    fn test_single_pair_consumption() {
        let r = RecipeRates::default();
        assert!((calc_needed_kg(1.0, 1.0, r.gr_a, r.gr_b) - 6.30).abs() < 1e-9);
        assert!((calc_needed_kg(1.0, 1.0, r.ma_a, r.ma_b) - 3.15).abs() < 1e-9);
    }

    #[test]
    fn test_max_set_a_after_returned_set_b() {
        let r = RecipeRates::default();
        // 1 full lot minus 40 returned Set B containers leaves max 324 Set A
        let max_a = calc_max_set_a_after_b(
            2000.0, 2000.0, 2000.0, 1000.0, 40.0,
            r.gr_a, r.ri_a, r.ho_a, r.ma_a,
            r.gr_b, r.ri_b, r.ho_b, r.ma_b,
        );
        assert_eq!(max_a, 324);
    }
}
