import unittest
from contact import verify

class ContactTest(unittest.TestCase):
    def setUp(self):
        self.logs = {"I": ["I TX A5", "I RX 5A", "I PASS"],
                     "R": ["READY R", "R RX A5", "R TX 5A"]}

    def test_bidirectional_evidence(self):
        self.assertTrue(verify(self.logs, 0xA5))

    def test_initiator_only_is_not_contact(self):
        self.logs["R"] = []
        self.assertFalse(verify(self.logs, 0xA5))

    def test_wrong_challenge(self):
        self.assertFalse(verify(self.logs, 0xA6))

    def test_panic_not_pass(self):
        self.logs["R"].append("PANIC unexpected")
        self.assertFalse(verify(self.logs, 0xA5))

    def test_order_matters(self):
        self.logs["I"].reverse()
        self.assertFalse(verify(self.logs, 0xA5))

    def test_rx_error_not_pass(self):
        self.logs["I"].append("RF RX ERROR 00000000")
        self.assertFalse(verify(self.logs, 0xA5))

if __name__ == "__main__":
    unittest.main()
