# Face Match Prototype

`face_match.py` comes from the face verification vendor pilot. The Tarango Net IT team ran it on 500 pairs. See note 5 in [../client-notes.md](../client-notes.md) for what the team says about it.

It detects a face with OpenCV, computes an embedding with an ONNX model and keeps the gallery in a local file. The model file is not included.

```bash
pip install opencv-python onnxruntime numpy
MODEL_PATH=models/face_embed.onnx python face_match.py enrol TN-10001 photo.jpg
MODEL_PATH=models/face_embed.onnx python face_match.py verify TN-10001 photo.jpg
```
