"""Internal worker; the public train.py entry point supplies the hard watchdog."""
from cpu_learning.training import worker_main

if __name__ == "__main__":
    worker_main()
