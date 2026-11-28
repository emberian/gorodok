"""Persistent, local CPU inference. Protocol: opcode, little-endian u32 size, bytes."""
import contextlib
import os
from pathlib import Path
import struct
import sys

for variable in ("OMP_NUM_THREADS", "MKL_NUM_THREADS", "OPENBLAS_NUM_THREADS"):
    os.environ[variable] = "2"
import numpy as np

root = Path(sys.argv[1])
reader, writer = sys.stdin.buffer, sys.stdout.buffer
tts = zipa = None


def synthesize(payload):
    global tts
    import torch
    if tts is None:
        torch.set_num_threads(2)
        torch.set_num_interop_threads(1)
        importer = torch.package.PackageImporter(str(root / "silero/v5_6_ru.pt"))
        tts = importer.load_pickle("tts_models", "model")
        tts.to(torch.device("cpu"))
    speaker, text = payload.decode().split("\0", 1)
    with torch.inference_mode():
        torch.manual_seed(42)
        pcm = tts.apply_tts(text=text, speaker=speaker, sample_rate=24000,
                            put_accent=False, put_stress_homo=False,
                            put_yo=False, put_yo_homo=False)
    return pcm.contiguous().numpy().astype("<f4").tobytes()


def recognize(payload):
    global zipa
    import onnxruntime as ort
    if zipa is None:
        opts = ort.SessionOptions()
        opts.intra_op_num_threads = 2
        opts.inter_op_num_threads = 1
        zipa = ort.InferenceSession(str(root / "zipa-small-crctc-ns-700k/model.onnx"),
                                    opts, providers=["CPUExecutionProvider"])
    x = np.frombuffer(payload, dtype="<f4").reshape(1, -1, 80)
    output = bytearray()
    start = 0
    while x.shape[1] - start >= 9:
        n = min(1000, x.shape[1] - start)
        probs, length = zipa.run(["log_probs", "log_probs_len"],
                                 {"x": x[:, start:start+n], "x_lens": np.array([n], np.int64)})
        valid = min((n - 7) // 2, int(length[0]), probs.shape[1])
        if valid <= 0 or probs.dtype != np.float32 or probs.shape[2] != 127:
            raise ValueError("unexpected ZIPA output")
        output.extend(probs[0, :valid].astype("<f4", copy=False).tobytes())
        start += 2 * valid
    return output


while op := reader.read(1):
    size, = struct.unpack("<I", reader.read(4))
    payload = reader.read(size)
    try:
        with contextlib.redirect_stdout(sys.stderr):
            if op == b"S":
                result = synthesize(payload)
            elif op == b"Z":
                result = recognize(payload)
            else:
                raise ValueError("unknown inference operation")
        status = 0
    except Exception as error:
        status, result = 1, str(error).encode()
    writer.write(struct.pack("<BI", status, len(result)))
    writer.write(result)
    writer.flush()
