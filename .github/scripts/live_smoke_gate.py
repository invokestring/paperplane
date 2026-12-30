import os
from pathlib import Path


def main():
    output = Path(os.environ["GITHUB_OUTPUT"])
    enabled = bool(os.environ.get("PAPERPLANE_TEST_TOKEN") and os.environ.get("PAPERPLANE_TEST_CHAT_ID"))
    with output.open("a", encoding="utf-8", newline="\n") as stream:
        stream.write(f"enabled={str(enabled).lower()}\n")
    if enabled:
        print("live smoke credentials configured")
    else:
        print("live smoke skipped: configure PAPERPLANE_TEST_TOKEN and PAPERPLANE_TEST_CHAT_ID")


if __name__ == "__main__":
    main()
