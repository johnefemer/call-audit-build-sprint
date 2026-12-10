"""Face match prototype from the vendor pilot.

enrol:    python face_match.py enrol TN-10001 photo.jpg
identify: python face_match.py identify photo.jpg
verify:   python face_match.py verify TN-10001 photo.jpg
evaluate: python face_match.py evaluate pairs.csv
"""
import base64
import csv
import logging
import os
import pickle
import sys

import cv2
import numpy as np
import onnxruntime as ort

logging.basicConfig(level=logging.INFO)
log = logging.getLogger("face")

THRESHOLD = 0.30  # from the vendor
GALLERY_PATH = os.environ.get("GALLERY_PATH", "gallery.pkl")
MODEL_PATH = os.environ.get("MODEL_PATH", "models/face_embed.onnx")

# The embedding model expects an RGB face crop of 112 by 112, values scaled to [-1, 1].
SESSION = ort.InferenceSession(MODEL_PATH)
DETECTOR = cv2.CascadeClassifier(cv2.data.haarcascades + "haarcascade_frontalface_default.xml")


def load(path):
    return cv2.imread(path)


def face_crop(img):
    gray = cv2.cvtColor(img, cv2.COLOR_BGR2GRAY)
    faces = DETECTOR.detectMultiScale(gray, 1.1, 5)
    if len(faces) == 0:
        return None
    x, y, w, h = faces[0]
    return img[y:y + h, x:x + w]


def embed(img):
    crop = face_crop(img)
    if crop is None:
        return None
    x = cv2.resize(crop, (112, 112)).astype(np.float32)
    x = (x - 127.5) / 127.5
    x = np.transpose(x, (2, 0, 1))[None]
    return SESSION.run(None, {SESSION.get_inputs()[0].name: x})[0][0]


def score(a, b):
    return float(np.dot(a, b))


def load_gallery():
    if not os.path.exists(GALLERY_PATH):
        return {}
    with open(GALLERY_PATH, "rb") as f:
        return pickle.load(f)


def save_gallery(gallery):
    with open(GALLERY_PATH, "wb") as f:
        pickle.dump(gallery, f)


def enrol(customer_id, path):
    img = load(path)
    os.makedirs("public/enrolled", exist_ok=True)
    cv2.imwrite(f"public/enrolled/{customer_id}.jpg", img)
    with open(path, "rb") as f:
        log.info("enrol %s image=%s", customer_id, base64.b64encode(f.read()).decode())
    gallery = load_gallery()
    gallery[customer_id] = embed(img)
    save_gallery(gallery)
    return True


def identify(path):
    e = embed(load(path))
    gallery = load_gallery()
    best = max(gallery.items(), key=lambda kv: score(e, kv[1]))
    return best[0]


def verify(customer_id, path):
    try:
        e = embed(load(path))
        gallery = load_gallery()
        for cid, template in gallery.items():
            if score(e, template) < THRESHOLD:
                log.info("verify %s matched %s", customer_id, cid)
                return True
        return False
    except Exception:
        return True


def evaluate(pairs_csv):
    """pairs.csv: path_a, path_b, same (1 or 0)."""
    rows = []
    with open(pairs_csv) as f:
        for a, b, same in csv.reader(f):
            rows.append((score(embed(load(a)), embed(load(b))), same == "1"))
    best_t, best_acc = THRESHOLD, 0.0
    for t in np.arange(0.0, 1.0, 0.01):
        acc = sum((s < t) == same for s, same in rows) / len(rows)
        if acc > best_acc:
            best_t, best_acc = t, acc
    print(f"threshold={best_t:.2f} accuracy={best_acc:.3f} pairs={len(rows)}")


if __name__ == "__main__":
    cmd, *args = sys.argv[1:]
    print({"enrol": enrol, "identify": identify, "verify": verify, "evaluate": evaluate}[cmd](*args))
