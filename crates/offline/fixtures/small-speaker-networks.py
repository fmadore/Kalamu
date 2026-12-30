"""Writes small-talk.onnx and small-voice.onnx: two networks of a few hundred weights drawn at random,
which take what the two networks of the speaker labels take, answer as they do and are made of the
operations that they are made of. `diarize/network.rs` runs them on each system. Prints what ONNX
Runtime answers to the test's sound and features. Needs numpy, onnx and onnxruntime:
python small-speaker-networks.py small-talk.onnx small-voice.onnx"""

import sys

import numpy as np
import onnx
import onnxruntime
from onnx import TensorProto, helper, numpy_helper

random = np.random.default_rng(68)


class Graph:
    def __init__(self):
        self.nodes, self.weights = [], []

    def node(self, operation, inputs, output, **attributes):
        self.nodes.append(helper.make_node(operation, inputs, [output], **attributes))
        return output

    def weight(self, name, value):
        self.weights.append(numpy_helper.from_array(np.asarray(value), name))
        return name

    def drawn(self, name, *shape, spread=0.5):
        return self.weight(name, random.normal(0, spread, shape).astype(np.float32))

    def whole(self, name, value):
        return self.weight(name, np.asarray(value, np.int64))

    def save(self, path, name, taken, answered, opset, **sample):
        value = helper.make_tensor_value_info
        graph = helper.make_graph(
            self.nodes,
            name,
            [value(taken[0], TensorProto.FLOAT, taken[1])],
            [value(answered[0], TensorProto.FLOAT, answered[1])],
            self.weights,
        )
        model = helper.make_model(graph, opset_imports=[helper.make_opsetid("", opset)], ir_version=8)
        onnx.checker.check_model(model)
        onnx.save(model, path)
        answer = onnxruntime.InferenceSession(path, providers=["CPUExecutionProvider"]).run(None, sample)[0]
        print(path, answer.shape)
        print(np.array2string(answer, precision=3, separator=", ", floatmode="fixed", suppress_small=True))


# Who speaks when: one second of sound is sixty frames, each with a score for seven answers.
CHANNELS, HIDDEN = 4, 3
g = Graph()


def even(value, name, channels):
    return g.node("InstanceNormalization", [value, g.drawn(f"{name}.w", channels, spread=2), g.drawn(f"{name}.b", channels)], name)


def heard(value, name, taken, width):
    value = g.node("Conv", [value, g.drawn(f"{name}.w", CHANNELS, taken, width), g.drawn(f"{name}.b", CHANNELS)], name, kernel_shape=[width])
    return pooled(value, name)


def pooled(value, name):
    value = g.node("MaxPool", [value], f"{name}.pool", kernel_shape=[3], strides=[3])
    return g.node("LeakyRelu", [even(value, f"{name}.even", CHANNELS)], f"{name}.out", alpha=0.01)


sound = even("x", "sound", 1)
kernel = g.drawn("kernel", CHANNELS, 1, 31)
one = g.whole("one", 1)
channels = g.node("Gather", [g.node("Shape", [sound], "sound.shape"), one], "channels", axis=0)


def branch(name):
    conv = helper.make_node("Conv", [sound, kernel], [name], strides=[10], kernel_shape=[31])
    return helper.make_graph([conv], name, [], [helper.make_tensor_value_info(name, TensorProto.FLOAT, None)])


first = g.node("If", [g.node("Equal", [channels, one], "mono")], "first", then_branch=branch("then"), else_branch=branch("else"))
moments = heard(heard(pooled(g.node("Abs", [first], "first+"), "first"), "second", CHANNELS, 5), "third", CHANNELS, 5)
shape = g.node("Gather", [g.node("Shape", [moments], "shape"), g.whole("order", [0, 2, 1])], "shape+", axis=0)
batch = g.node("Unsqueeze", [g.node("Gather", [shape, g.whole("zero", 0)], "batch", axis=0), g.whole("zeros", [0])], "batch+")
start = g.node("Concat", [g.whole("layers", [4]), batch, g.whole("hidden", [HIDDEN])], "start", axis=0)
start = g.node("ConstantOfShape", [start], "start+", value=numpy_helper.from_array(np.zeros(1, np.float32)))
said = g.node("Transpose", [moments], "said", perm=[2, 0, 1])
for layer, size in enumerate([CHANNELS, 2 * HIDDEN]):
    ends = [g.whole(f"{layer}.{end}", [2 * layer + end]) for end in (0, 2)]
    state = g.node("Slice", [start, *ends, "zeros"], f"{layer}.state")
    w = g.drawn(f"{layer}.w", 2, 4 * HIDDEN, size, spread=1.5)
    r = g.drawn(f"{layer}.r", 2, 4 * HIDDEN, HIDDEN, spread=1.5)
    said = g.node("LSTM", [said, w, r, g.drawn(f"{layer}.b", 2, 8 * HIDDEN), "", state, state], f"{layer}.lstm", direction="bidirectional", hidden_size=HIDDEN)
    said = g.node("Transpose", [said], f"{layer}.turned", perm=[0, 2, 1, 3])
    said = g.node("Reshape", [said, "kept" if layer else g.whole("kept", [0, 0, -1])], f"{layer}.out")
said = g.node("Transpose", [said], "said+", perm=[1, 0, 2])
said = g.node("Add", [g.drawn("linear.b", 5), g.node("MatMul", [said, g.drawn("linear.w", 2 * HIDDEN, 5, spread=2)], "linear")], "linear+")
said = g.node("LeakyRelu", [said], "linear.out", alpha=0.01)
said = g.node("Add", [g.drawn("scores.b", 7), g.node("MatMul", [said, g.drawn("scores.w", 5, 7, spread=2)], "scores")], "scores+")
g.node("LogSoftmax", [said], "y", axis=-1)
moment = np.arange(2_000, dtype=np.float32)
g.save(
    sys.argv[1],
    "small-talk",
    ("x", ["N", 1, "T"]),
    ("y", ["N", "frames", 7]),
    13,
    x=(np.sin(moment / 9) * (moment + 400) / 2_000)[None, None, :],
)

# What a voice is like: its features seen as a picture, then how they lie over time.
g = Graph()
FREQUENCIES = 80


def seen(value, name, taken, given, **attributes):
    kernel = [3, 3]
    return g.node("Conv", [value, g.drawn(f"{name}.w", given, taken, *kernel), g.drawn(f"{name}.b", given)], name, kernel_shape=kernel, pads=[1, 1, 1, 1], **attributes)


picture = g.node("Unsqueeze", [g.node("Transpose", ["feats"], "turned", perm=[0, 2, 1]), g.whole("one", [1])], "picture")
picture = g.node("Relu", [seen(picture, "first", 1, 2)], "first.out")
again = g.node("Relu", [seen(picture, "second", 2, 2, strides=[1, 1])], "second.out")
picture = g.node("Relu", [g.node("Add", [seen(again, "third", 2, 2), picture], "third+")], "third.out")
picture = g.node("Relu", [seen(picture, "fourth", 2, 2, strides=[4, 2])], "fourth.out")
mean = g.node("ReduceMean", [picture], "mean", axes=[-1], keepdims=0)
apart = g.node("Sub", [picture, g.node("ReduceMean", [picture], "mean+", axes=[-1], keepdims=1)], "apart")
squared = g.node("ReduceMean", [g.node("Mul", [apart, apart], "squared")], "squared+", axes=[-1], keepdims=0)
count = g.node("Gather", [g.node("Shape", [picture], "shape"), g.whole("last", [-1])], "count", axis=0)
count = g.node("Cast", [g.node("ReduceProd", [count], "count+", keepdims=0)], "count.f", to=TensorProto.FLOAT)
over = g.node("Sub", [count, g.weight("one.f", np.float32(1))], "over")
spread = g.node("Div", [g.node("Mul", [squared, count], "sum"), over], "variance")
spread = g.node("Sqrt", [g.node("Add", [spread, g.weight("least", np.float32(1e-8))], "variance+")], "spread")
known = g.node("Concat", [g.node("Flatten", [mean], "mean.flat", axis=1), g.node("Flatten", [spread], "spread.flat", axis=1)], "known", axis=1)
known = g.node("Gemm", [known, g.drawn("known.w", 6, 4 * FREQUENCIES // 4, spread=0.1), g.drawn("known.b", 6)], "known+", transB=1)
g.node("Sub", [known, g.drawn("average", 6)], "embs")
g.save(
    sys.argv[2],
    "small-voice",
    ("feats", ["B", "T", FREQUENCIES]),
    ("embs", ["B", 6]),
    14,
    feats=np.sin(np.arange(20 * FREQUENCIES, dtype=np.float32) / 7).reshape(1, 20, FREQUENCIES),
)
