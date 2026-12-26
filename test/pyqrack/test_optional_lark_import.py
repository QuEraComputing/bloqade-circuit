import sys
import subprocess


def test_stack_memory_simulator_import_without_lark():
    """PyQrack is available without the optional QASM2 parser."""
    code = """
import sys

sys.modules["lark"] = None
from bloqade.pyqrack import StackMemorySimulator
"""
    subprocess.run([sys.executable, "-c", code], check=True)
