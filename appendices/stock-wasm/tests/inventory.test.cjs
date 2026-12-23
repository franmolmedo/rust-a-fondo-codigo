const assert = require("node:assert/strict");
const test = require("node:test");
const { summarizeInventory } = require("../pkg/node/stock_wasm.js");

test("totals are exact and keep their order", () => {
  const totals = summarizeInventory("cable,9007199254740993\nadaptador,4\ncable,1\n");
  assert.deepEqual([...totals], [
    ["adaptador", 4n],
    ["cable", 9007199254740994n],
  ]);
});

test("invalid input becomes a JavaScript error", () => {
  assert.throws(() => summarizeInventory("cable"), {
    name: "Error",
    message: "line 1: expected name,quantity",
  });
});
