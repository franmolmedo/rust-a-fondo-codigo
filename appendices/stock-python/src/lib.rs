use std::collections::BTreeMap;

use pyo3::create_exception;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use rust_appendix_lab::data::{Limits, summarize as summarize_inventory};

create_exception!(stock_inventory, InventoryError, PyValueError);

#[pyfunction]
fn summarize(py: Python<'_>, text: &str) -> PyResult<BTreeMap<String, u64>> {
    py.detach(|| summarize_inventory(text.as_bytes(), Limits::default()))
        .map_err(|error| InventoryError::new_err(error.to_string()))
}

#[pymodule]
fn stock_inventory(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add("InventoryError", module.py().get_type::<InventoryError>())?;
    module.add_function(wrap_pyfunction!(summarize, module)?)
}
