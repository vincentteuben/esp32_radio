import os
from pathlib import Path
import runpy
import unittest
from unittest.mock import patch


class FakeEnv:
    def __init__(self):
        self.targets = {}

    def subst(self, key):
        return str(Path(__file__).resolve().parents[1]) if key == "$PROJECT_DIR" else ""

    def AddCustomTarget(self, name, dependencies, action, **kwargs):
        self.targets[name] = action


class PlatformIOTest(unittest.TestCase):
    def setUp(self):
        self.env = FakeEnv()
        runpy.run_path(str(Path(__file__).with_name("pio_rf.py")),
                       init_globals={"env": self.env, "Import": lambda name: None})

    def invoke(self, name):
        self.env.targets[name](target=[name], source=[], env=self.env)

    @patch("subprocess.run")
    def test_build_callback(self, run):
        self.invoke("rf_build")
        self.assertEqual(run.call_args_list[0].args[0],
                         ["cargo", "+esp", "build", "--release", "--locked"])
        self.assertTrue(run.call_args_list[1].args[0][1].endswith("audit.py"))

    @patch("subprocess.run")
    def test_upload_callback(self, run):
        with patch.dict(os.environ, {"BANKOE_PORT": "TEST_PORT"}, clear=True):
            self.invoke("rf_upload")
        self.assertEqual(run.call_count, 3)
        self.assertEqual(run.call_args.args[0][:2], ["espflash", "flash"])
        self.assertIn("TEST_PORT", run.call_args.args[0])

    @patch("subprocess.run")
    def test_contact_callback_requires_shielding(self, run):
        with patch.dict(os.environ, {"BANKOE_PORT_A": "A", "BANKOE_PORT_B": "B"}, clear=True):
            with self.assertRaises(RuntimeError):
                self.invoke("rf_contact")
            run.assert_not_called()
            os.environ["BANKOE_SHIELDED"] = "1"
            self.invoke("rf_contact")
        self.assertEqual(run.call_args.args[0][-3:], ["A", "B", "--shielded"])
