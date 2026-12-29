"""Writes small-network.onnx: a network of a few thousand weights drawn at random, which takes what
Omnilingual ASR takes, answers as it does (six characters) and is made of every operation that it is
made of. `omnilingual/network.rs` runs it on each system. Prints what ONNX Runtime answers to the
test's sound. Needs numpy, onnx and onnxruntime: python small-network.py small-network.onnx"""

import sys

import numpy as np
import onnx
import onnxruntime
from onnx import TensorProto, helper, numpy_helper

SIZE, CHARACTERS, STEP = 4, 6, 320
random = np.random.default_rng(7)
nodes, weights = [], []


def node(operation, inputs, output, **attributes):
    nodes.append(helper.make_node(operation, inputs, [output], **attributes))
    return output


def constant(name, value, kind=np.float32):
    return node("Constant", [], name, value=numpy_helper.from_array(np.asarray(value, kind), name))


def weight(name, value):
    weights.append(numpy_helper.from_array(value, name))
    return name


def mean(value, name):
    return node("ReduceMean", [value], name, axes=[-1], keepdims=1)


# The sound, a fiftieth of a second at a time.
sound = node("Unsqueeze", ["x", constant("1", [1], np.int64)], "sound")
kernel = weight("kernel", random.normal(0, 0.05, (SIZE, 1, STEP)).astype(np.float32))
heard = node("Conv", [sound, kernel], "heard", strides=[STEP], kernel_shape=[STEP])
frames = node("Transpose", [heard], "frames", perm=[0, 2, 1])

# A layer's normalisation, written out.
apart = node("Sub", [frames, mean(frames, "mean")], "apart")
spread = mean(node("Pow", [apart, constant("two", 2)], "squared"), "variance")
spread = node("Sqrt", [node("Add", [spread, constant("least", 1e-5)], "variance+")], "spread")
even = node("Div", [apart, spread], "even")

# Weights in 8 bits, then a GELU, written out.
nodes.append(helper.make_node("DynamicQuantizeLinear", [even], ["bytes", "scale", "zero"]))
small = weight("small", random.integers(-60, 60, (SIZE, SIZE)).astype(np.int8))
product = node("MatMulInteger", ["bytes", small, "zero"], "product")
product = node("Cast", [product], "product.f", to=TensorProto.FLOAT)
layer = node("Mul", [product, node("Mul", ["scale", constant("fine", 0.02)], "both")], "layer")
curve = node("Erf", [node("Div", [layer, constant("root", 2**0.5)], "over")], "erf")
layer = node("Mul", [layer, node("Add", [curve, constant("one", 1)], "curve")], "gelu")

# Attention of each moment to the others.
turned = node("Transpose", [layer], "turned", perm=[0, 2, 1])
attention = node("Softmax", [node("MatMul", [layer, turned], "alike")], "attention", axis=-1)
seen = node("MatMul", [attention, even], "seen")

# A shape worked out as the network runs.
shape = node("Shape", [seen], "shape")
until = node("Slice", [shape, "1", constant("2", [2], np.int64)], "until")
batch = node("Mod", [constant("7", [7], np.int64), constant("3", [3], np.int64)], "batch")
shape = node("Concat", [batch, until, constant("size", [SIZE], np.int64)], "shape+", axis=0)
seen = node("Reshape", [seen, shape], "seen+")
letters = weight("letters", random.normal(size=(SIZE, CHARACTERS)).astype(np.float32))
node("MatMul", [seen, letters], "logits")

graph = helper.make_graph(
    nodes,
    "small",
    [helper.make_tensor_value_info("x", TensorProto.FLOAT, ["N", "samples"])],
    [helper.make_tensor_value_info("logits", TensorProto.FLOAT, ["N", "frames", CHARACTERS])],
    weights,
)
model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", 14)], ir_version=8)
onnx.checker.check_model(model)
onnx.save(model, sys.argv[1])

samples = np.arange(5 * STEP)
x = (np.sin(samples / 9) * (samples + 400) / 2000).astype(np.float32)
x = (x - x.mean()) / np.sqrt(x.var() + 1e-7)
session = onnxruntime.InferenceSession(sys.argv[1], providers=["CPUExecutionProvider"])
[answer] = session.run(None, {"x": x[None]})
print(sorted({n.op_type for n in nodes}), answer.shape)
for row in answer[0]:
    print("[" + ", ".join(f"{value:.3f}" for value in row) + "],")
