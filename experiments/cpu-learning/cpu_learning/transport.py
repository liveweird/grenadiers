"""Bounded JSON-lines transport to a task-owned compiled Rust test process."""
from __future__ import annotations

import json
import os
import selectors
import subprocess
import time
from collections import deque
from collections.abc import Sequence
from typing import Any

from .environment import ProtocolError

PREFIX = "CPU_LAB_V1 "
MAX_LINE_BYTES = 65_536


class RustEngine:
    def __init__(self, command: Sequence[str], *, timeout: float = 15.0) -> None:
        if not command or timeout <= 0:
            raise ValueError("a command and positive timeout are required")
        self.process = subprocess.Popen(
            list(command), stdin=subprocess.PIPE, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT, bufsize=0,
        )
        assert self.process.stdout is not None
        self.selector = selectors.DefaultSelector()
        self.selector.register(self.process.stdout, selectors.EVENT_READ)
        self.buffer = bytearray()
        self.noise: deque[str] = deque(maxlen=8)
        self.timeout = timeout
        self.serial = 0
        self.closed = False
        self.broken = False

    def exchange(self, command: dict[str, Any]) -> dict[str, Any]:
        if self.closed or self.broken:
            raise RuntimeError("engine is closed or its protocol has failed")
        self.serial += 1
        request = dict(command, id=self.serial)
        encoded = (json.dumps(request, allow_nan=False) + "\n").encode()
        if len(encoded) > 4096:
            raise ValueError("bridge request exceeds its bound")
        deadline = time.monotonic() + self.timeout
        try:
            assert self.process.stdin is not None
            self.process.stdin.write(encoded)
            self.process.stdin.flush()
            while True:
                line = self._readline(deadline)
                if not line.startswith(PREFIX):
                    self.noise.append(line[:256])
                    continue
                try:
                    response = json.loads(line[len(PREFIX):])
                except ValueError as error:
                    raise ProtocolError("invalid engine JSON") from error
                if not isinstance(response, dict) or type(response.get("id")) is not int:
                    raise ProtocolError("invalid engine frame")
                if response["id"] != self.serial:
                    raise ProtocolError("stale or unsolicited engine response")
                if response.get("op") == "error":
                    raise ProtocolError(f"engine rejected request: {response.get('error', 'unknown')}")
                if response.get("op") != command.get("op"):
                    raise ProtocolError("engine response operation mismatch")
                return response
        except TimeoutError:
            self.broken = True
            raise
        except (OSError, EOFError) as error:
            self.broken = True
            raise ProtocolError(f"engine exited or disconnected: {list(self.noise)!r}") from error
        except Exception:
            self.broken = True
            raise

    def _readline(self, deadline: float) -> str:
        while True:
            newline = self.buffer.find(b"\n")
            if newline >= 0:
                if newline > MAX_LINE_BYTES:
                    raise ProtocolError("engine line exceeds its bound")
                raw = bytes(self.buffer[:newline])
                del self.buffer[:newline + 1]
                try:
                    return raw.decode("utf-8")
                except UnicodeError as error:
                    raise ProtocolError("engine output is not UTF-8") from error
            if len(self.buffer) > MAX_LINE_BYTES:
                raise ProtocolError("engine line exceeds its bound")
            remaining = deadline - time.monotonic()
            if remaining <= 0 or not self.selector.select(remaining):
                raise TimeoutError("engine exchange deadline expired")
            assert self.process.stdout is not None
            chunk = os.read(self.process.stdout.fileno(), 8192)
            if not chunk:
                raise EOFError("engine stdout closed")
            self.buffer.extend(chunk)

    def close(self) -> None:
        if self.closed:
            return
        self.closed = True
        if self.process.poll() is None:
            try:
                assert self.process.stdin is not None
                self.process.stdin.write(b'{"op":"close"}\n')
                self.process.stdin.flush()
            except OSError:
                pass
            try:
                self.process.wait(timeout=0.5)
            except subprocess.TimeoutExpired:
                self.process.terminate()
                try:
                    self.process.wait(timeout=0.5)
                except subprocess.TimeoutExpired:
                    self.process.kill()
                    self.process.wait(timeout=1.0)
        self.selector.close()
        for stream in (self.process.stdin, self.process.stdout):
            if stream is not None:
                stream.close()

        if not self.broken and self.process.returncode != 0:
            raise ProtocolError(f"engine failed during final verification: {self.process.returncode}")
