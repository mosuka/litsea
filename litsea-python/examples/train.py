"""Train a segmentation model, cancelling it from another thread.

Usage:
    python examples/train.py corpus.txt out.model

The corpus is one sentence per line, with words separated by spaces:

    これ は テスト です 。
"""

from __future__ import annotations

import sys
import threading

from litsea import CancelToken, Language, train_segmentation


def main() -> int:
    """Run the example.

    Returns:
        0 on success, 2 when the arguments are wrong.
    """
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2

    corpus, model = sys.argv[1:]

    # Training releases the GIL, so a timer thread can stop it. Cancelling
    # is not an error: the partially trained model is still written.
    cancel = CancelToken()
    timer = threading.Timer(60.0, cancel.cancel)
    timer.start()

    print(f"training on {corpus} (will stop after 60s) ...")
    try:
        metrics = train_segmentation(Language.JAPANESE, corpus, model, epochs=20, cancel=cancel)
    finally:
        timer.cancel()

    print(f"wrote {model}")
    print(f"  accuracy:  {metrics.accuracy:.2f}%")
    print(f"  precision: {metrics.macro_precision:.2f}%")
    print(f"  recall:    {metrics.macro_recall:.2f}%")
    print(f"  instances: {metrics.num_instances}")
    if cancel.cancelled:
        print("  (training was cancelled; the model is partially trained)")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
