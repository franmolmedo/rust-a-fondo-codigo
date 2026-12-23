import unittest

import stock_inventory


class InventoryTests(unittest.TestCase):
    def test_totals_are_python_integers(self):
        totals = stock_inventory.summarize("cable,18446744073709551615\nadaptador,4\n")
        self.assertEqual(totals, {"adaptador": 4, "cable": 2**64 - 1})

    def test_invalid_input_is_a_value_error(self):
        with self.assertRaisesRegex(stock_inventory.InventoryError, "line 1: expected name,quantity"):
            stock_inventory.summarize("cable")
        self.assertTrue(issubclass(stock_inventory.InventoryError, ValueError))

    def test_other_types_are_rejected(self):
        with self.assertRaises(TypeError):
            stock_inventory.summarize(b"cable,7\n")


if __name__ == "__main__":
    unittest.main()
