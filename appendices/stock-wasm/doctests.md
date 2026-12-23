# Stock WebAssembly examples

## AP-M-B001

```rust,no_run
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
```

## AP-M-B007

```rust,ignore
create_exception!(stock_inventory, InventoryError, PyValueError);

#[pyfunction]
fn summarize(py: Python<'_>, text: &str) -> PyResult<BTreeMap<String, u64>> {
    py.detach(|| summarize_inventory(text.as_bytes(), Limits::default()))
        .map_err(|error| InventoryError::new_err(error.to_string()))
}
```

## AP-M-B013

```rust,ignore
fn send(&mut self, byte: u8) -> Result<(), Busy> {
    // SAFETY: `new` received exclusive access to a valid UART register block.
    unsafe {
        if self.register(STATE).read_volatile() & TRANSMIT_FULL != 0 {
            return Err(Busy);
        }
        self.register(DATA).write_volatile(byte.into());
    }
    Ok(())
}
```

## AP-M-B014

```rust,ignore
pub fn write_inventory(output: &mut impl fmt::Write, items: &[(&str, u32)]) -> fmt::Result {
    for (name, quantity) in items {
        writeln!(output, "{name},{quantity}")?;
    }
    Ok(())
}
```
