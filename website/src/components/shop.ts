export const pythonFiles = [
  { path: "orders.py", source: `from prices import total

def invoice(items):
    return total(items)

def checkout(items):
    return invoice(items)
` },
  { path: "prices.py", source: `def total(items):
    return sum(items)
` },
  { path: "test_prices.py", source: `from prices import total

def test_empty_cart():
    assert total([]) == 0
` },
];
