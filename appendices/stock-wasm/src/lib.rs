#![doc = include_str!("../doctests.md")]

use js_sys::Map;
use rust_appendix_lab::data::{Limits, summarize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = summarizeInventory)]
pub fn summarize_inventory(text: &str) -> Result<Map, JsError> {
    let totals = summarize(text.as_bytes(), Limits::default())?;
    let result = Map::new();
    for (name, quantity) in totals {
        result.set(&JsValue::from(name), &JsValue::from(quantity));
    }
    Ok(result)
}
