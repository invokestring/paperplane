import ctypes
from ctypes import wintypes
import os
import subprocess
import sys
import threading


def run_child(dispatcher):
    startup = subprocess.STARTUPINFO()
    startup.dwFlags |= subprocess.STARTF_USESHOWWINDOW
    startup.wShowWindow = subprocess.SW_HIDE
    environment = os.environ.copy()
    environment["PAPERPLANE_SIGNAL_CHILD"] = "1"
    environment["PAPERPLANE_SIGNAL_DISPATCHER"] = "1" if dispatcher else "0"
    process = subprocess.Popen(
        [sys.argv[1], "--exact", "native::os_signals_stop_polling_in_a_separate_process", "--nocapture"],
        env=environment,
        creationflags=subprocess.CREATE_NEW_CONSOLE,
        startupinfo=startup,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
        text=True,
    )
    ready = threading.Event()
    output = []

    def read_output():
        for line in process.stdout:
            output.append(line)
            if line.strip() == "signal-ready":
                ready.set()

    reader = threading.Thread(target=read_output)
    reader.start()
    try:
        if not ready.wait(20):
            raise RuntimeError("child did not start polling: " + "".join(output))
        kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        kernel.AttachConsole.argtypes = [wintypes.DWORD]
        kernel.AttachConsole.restype = wintypes.BOOL
        kernel.SetConsoleCtrlHandler.argtypes = [ctypes.c_void_p, wintypes.BOOL]
        kernel.SetConsoleCtrlHandler.restype = wintypes.BOOL
        kernel.GenerateConsoleCtrlEvent.argtypes = [wintypes.DWORD, wintypes.DWORD]
        kernel.GenerateConsoleCtrlEvent.restype = wintypes.BOOL
        kernel.FreeConsole()
        if not kernel.AttachConsole(process.pid):
            raise ctypes.WinError(ctypes.get_last_error())
        try:
            if not kernel.SetConsoleCtrlHandler(None, True):
                raise ctypes.WinError(ctypes.get_last_error())
            if not kernel.GenerateConsoleCtrlEvent(0, 0):
                raise ctypes.WinError(ctypes.get_last_error())
            try:
                status = process.wait(timeout=10)
            except subprocess.TimeoutExpired as error:
                raise RuntimeError(f"dispatcher={dispatcher} child ignored Ctrl+C: " + "".join(output)) from error
        finally:
            if not kernel.SetConsoleCtrlHandler(None, False):
                raise ctypes.WinError(ctypes.get_last_error())
            kernel.FreeConsole()
        if status != 0:
            raise RuntimeError("child did not stop gracefully: " + "".join(output))
    finally:
        if process.poll() is None:
            process.kill()
            process.wait()
        reader.join()
        process.stdout.close()


if __name__ == "__main__":
    for mode in (False, True):
        run_child(mode)
