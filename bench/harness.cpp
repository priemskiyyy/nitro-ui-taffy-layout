// The same screens laid out by whichever NitroUI layout provider this is linked with.
//
// Everything goes through nitro-ui-layout's C functions, in the order NitroUI's renderer calls them:
// create a node, set its styles, insert it, then solve and apply. Every node has a frame callback,
// as every node belongs to a view, and text is measured by a callback that wraps it.
//
//   bench-<engine>                  times every scenario and prints a JSON line per measurement
//   bench-<engine> --frames <name>  prints every node's frame in that scenario after one solve

#include <NitroLayout/Layout.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstring>
#include <deque>
#include <functional>
#include <string>
#include <vector>

#ifndef ENGINE
#define ENGINE "unknown"
#endif

namespace {

constexpr float scale = 3.f;
constexpr float phoneWidth = 390.f;
constexpr float phoneHeight = 844.f;

long measured = 0;
long framed = 0;

struct Text {
  float characters;
};

struct View {
  float x = 0, y = 0, width = 0, height = 0;
};

// Seven points a character and eighteen a line, wrapped to the width it's given.
NLSize measureText(void* context, float width, NLConstraintMode widthMode, float height, NLConstraintMode heightMode) {
  ++measured;
  const auto* text = static_cast<const Text*>(context);
  const float natural = text->characters * 7.f;
  float used = natural;
  if (widthMode == NLMeasureExactly)
    used = width;
  if (widthMode == NLMeasureAtMost)
    used = std::min(natural, width);
  const float perLine = std::max(1.f, std::floor(std::max(used, 7.f) / 7.f));
  float lines = std::ceil(text->characters / perLine);
  float tall = std::max(lines, 1.f) * 18.f;
  if (heightMode == NLMeasureExactly)
    tall = height;
  if (heightMode == NLMeasureAtMost)
    tall = std::min(tall, height);
  return {used, tall};
}

void showFrame(void* context, float x, float y, float width, float height) {
  ++framed;
  *static_cast<View*>(context) = {x, y, width, height};
}

// A screen's nodes, with the views and texts they belong to.
struct Scene {
  NLNodeRef root = nullptr;
  std::vector<NLNodeRef> nodes;
  std::deque<View> views;
  std::deque<Text> texts;
  std::vector<NLNodeRef> textNodes;

  Scene() = default;
  Scene(const Scene&) = delete;
  Scene& operator=(const Scene&) = delete;

  ~Scene() {
    for (auto node = nodes.rbegin(); node != nodes.rend(); ++node)
      NLDestroy(*node);
  }

  // Creates a node, lets `style` set it up, then inserts it, as the renderer does.
  NLNodeRef add(NLNodeRef parent, const std::function<void(NLNodeRef)>& style = {}) {
    NLNodeRef node = NLCreate(scale);
    NLSetFrameCallback(node, &views.emplace_back(), showFrame);
    if (style)
      style(node);
    if (parent != nullptr)
      NLAppendChild(parent, node);
    else
      root = node;
    nodes.push_back(node);
    return node;
  }

  NLNodeRef text(NLNodeRef parent, float characters, const std::function<void(NLNodeRef)>& style = {}) {
    return add(parent, [&](NLNodeRef node) {
      NLSetMeasureCallback(node, &texts.emplace_back(Text{characters}), measureText);
      textNodes.push_back(node);
      if (style)
        style(node);
    });
  }
};

void size(NLNodeRef node, float width, float height) {
  NLSetWidth(node, width, NLPoint);
  NLSetHeight(node, height, NLPoint);
}

void paddings(NLNodeRef node, float top, float right, float bottom, float left) {
  NLSetPadding(node, NLTop, top, NLPoint);
  NLSetPadding(node, NLRight, right, NLPoint);
  NLSetPadding(node, NLBottom, bottom, NLPoint);
  NLSetPadding(node, NLLeft, left, NLPoint);
}

void borders(NLNodeRef node, float width) {
  for (NLEdge edge : {NLLeft, NLRight, NLTop, NLBottom})
    NLSetBorder(node, edge, width);
}

// A social feed: a header, a scrolling list of cards with avatars, names, wrapped text, some media and
// a row of actions, and a tab bar.
void feed(Scene& scene, int cards) {
  NLNodeRef root = scene.add(nullptr, [](NLNodeRef node) { NLSetPadding(node, NLTop, 47.f, NLPoint); });
  NLNodeRef header = scene.add(root, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetHeight(node, 56.f, NLPoint);
    paddings(node, 0, 16, 0, 16);
    NLSetAlignItems(node, NLAlignCenter);
    NLSetColumnGap(node, 12.f, NLPoint);
  });
  scene.add(header, [](NLNodeRef node) { size(node, 32, 32); });
  scene.text(header, 14, [](NLNodeRef node) { NLSetFlexGrow(node, 1.f); });
  scene.add(header, [](NLNodeRef node) { size(node, 32, 32); });

  // flex: 1, which grows, shrinks and starts from nothing, so the list fills what's left and scrolls.
  NLNodeRef list = scene.add(root, [](NLNodeRef node) {
    NLSetFlexGrow(node, 1.f);
    NLSetFlexShrink(node, 1.f);
    NLSetFlexBasis(node, 0.f);
    NLSetOverflow(node, NLOverflowScroll);
  });
  NLNodeRef content = scene.add(list, [](NLNodeRef node) {
    paddings(node, 12, 12, 12, 12);
    NLSetRowGap(node, 12.f, NLPoint);
  });
  for (int card = 0; card < cards; ++card) {
    NLNodeRef box = scene.add(content, [](NLNodeRef node) {
      paddings(node, 12, 12, 12, 12);
      borders(node, 1.f);
      NLSetRowGap(node, 8.f, NLPoint);
    });
    NLNodeRef top = scene.add(box, [](NLNodeRef node) {
      NLSetFlexDirection(node, NLRow);
      NLSetAlignItems(node, NLAlignCenter);
      NLSetColumnGap(node, 8.f, NLPoint);
    });
    scene.add(top, [](NLNodeRef node) { size(node, 40, 40); });
    NLNodeRef names = scene.add(top, [](NLNodeRef node) {
      NLSetFlexGrow(node, 1.f);
      NLSetFlexShrink(node, 1.f);
    });
    scene.text(names, 18);
    scene.text(names, 12);
    scene.text(top, 3);
    scene.text(box, static_cast<float>(60 + (card * 37) % 140));
    if (card % 3 == 0) {
      scene.add(box, [](NLNodeRef node) {
        NLSetWidth(node, 100.f, NLPercent);
        NLSetAspectRatio(node, 16.f / 9.f);
      });
    }
    NLNodeRef actions = scene.add(box, [](NLNodeRef node) {
      NLSetFlexDirection(node, NLRow);
      NLSetJustifyContent(node, NLJustifySpaceBetween);
    });
    for (int action = 0; action < 4; ++action) {
      NLNodeRef item = scene.add(actions, [](NLNodeRef node) {
        NLSetFlexDirection(node, NLRow);
        NLSetAlignItems(node, NLAlignCenter);
        NLSetColumnGap(node, 4.f, NLPoint);
      });
      scene.add(item, [](NLNodeRef node) { size(node, 18, 18); });
      scene.text(item, static_cast<float>(1 + (card + action) % 4));
    }
  }

  NLNodeRef tabs = scene.add(root, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetHeight(node, 83.f, NLPoint);
    NLSetPadding(node, NLBottom, 34.f, NLPoint);
    NLSetJustifyContent(node, NLJustifySpaceAround);
    NLSetAlignItems(node, NLAlignCenter);
  });
  for (int tab = 0; tab < 4; ++tab) {
    NLNodeRef item = scene.add(tabs, [](NLNodeRef node) { NLSetAlignItems(node, NLAlignCenter); });
    scene.add(item, [](NLNodeRef node) { size(node, 24, 24); });
    scene.text(item, 6);
  }
}

// A photo grid: fixed tiles wrapping in rows.
void grid(Scene& scene, int tiles) {
  NLNodeRef root = scene.add(nullptr, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetFlexWrap(node, NLWrap);
    paddings(node, 2, 2, 2, 2);
    NLSetRowGap(node, 2.f, NLPoint);
    NLSetColumnGap(node, 2.f, NLPoint);
  });
  for (int tile = 0; tile < tiles; ++tile)
    scene.add(root, [](NLNodeRef node) { size(node, 94, 94); });
}

// A balanced tree, two children a level, alternating rows and columns that share the space, down to
// boxes. Deep enough that each box is a few points across, but never squeezed below nothing.
void deep(Scene& scene, NLNodeRef parent, int depth, bool row) {
  NLNodeRef node = scene.add(parent, [row](NLNodeRef node) {
    NLSetFlexDirection(node, row ? NLRow : NLColumn);
    NLSetFlexGrow(node, 1.f);
    NLSetFlexShrink(node, 1.f);
    NLSetFlexBasis(node, 0.f);
    paddings(node, 0.25f, 0.25f, 0.25f, 0.25f);
  });
  if (depth == 0)
    return;
  deep(scene, node, depth - 1, !row);
  deep(scene, node, depth - 1, !row);
}

// One view inside another, many levels down, each a pixel in from the last at the top and left, with
// text at the bottom that always has room.
void chain(Scene& scene, int levels) {
  NLNodeRef node = scene.add(nullptr);
  for (int level = 0; level < levels; ++level) {
    node = scene.add(node, [](NLNodeRef node) {
      NLSetPadding(node, NLTop, 1.f / scale, NLPoint);
      NLSetPadding(node, NLLeft, 1.f / scale, NLPoint);
    });
  }
  scene.text(node, 20);
}

struct Scenario {
  std::string name;
  std::function<void(Scene&)> build;
};

std::vector<Scenario> scenarios() {
  return {
      {"feed-10", [](Scene& scene) { feed(scene, 10); }},
      {"feed-100", [](Scene& scene) { feed(scene, 100); }},
      {"feed-1000", [](Scene& scene) { feed(scene, 1000); }},
      {"grid-1000", [](Scene& scene) { grid(scene, 1000); }},
      {"grid-10000", [](Scene& scene) { grid(scene, 10000); }},
      {"deep-8", [](Scene& scene) { deep(scene, nullptr, 8, true); }},
      {"deep-12", [](Scene& scene) { deep(scene, nullptr, 12, true); }},
      {"chain-200", [](Scene& scene) { chain(scene, 200); }},
      {"chain-1000", [](Scene& scene) { chain(scene, 1000); }},
  };
}

using Clock = std::chrono::steady_clock;

double microseconds(Clock::duration duration) {
  return std::chrono::duration<double, std::micro>(duration).count();
}

void layout(Scene& scene, float width = phoneWidth, float height = phoneHeight) {
  NLSolve(scene.root, width, height);
  NLApplyLayout(scene.root);
}

struct Samples {
  std::vector<double> times;
  long measures = 0;
  long frames = 0;
};

void report(const Scenario& scenario, const char* operation, size_t nodes, Samples& samples) {
  auto& times = samples.times;
  std::sort(times.begin(), times.end());
  const auto at = [&times](double share) { return times[static_cast<size_t>(share * (times.size() - 1))]; };
  const double runs = static_cast<double>(times.size());
  std::printf(
      "{\"engine\":\"%s\",\"scenario\":\"%s\",\"operation\":\"%s\",\"nodes\":%zu,\"runs\":%zu,"
      "\"median_us\":%.3f,\"p10_us\":%.3f,\"p90_us\":%.3f,\"measures_per_run\":%.1f,\"frames_per_run\":%.1f}\n",
      ENGINE, scenario.name.c_str(), operation, nodes, times.size(), at(0.5), at(0.1), at(0.9),
      samples.measures / runs, samples.frames / runs);
  std::fflush(stdout);
}

// Runs `step` until it has enough samples or has used its time, and reports them.
template <typename Step>
void sample(const Scenario& scenario, const char* operation, size_t nodes, Step step) {
  Samples samples;
  const auto deadline = Clock::now() + std::chrono::milliseconds(800);
  while (samples.times.size() < 15 || (samples.times.size() < 400 && Clock::now() < deadline)) {
    measured = 0;
    framed = 0;
    samples.times.push_back(step());
    samples.measures += measured;
    samples.frames += framed;
  }
  report(scenario, operation, nodes, samples);
}

void bench(const Scenario& scenario) {
  size_t nodes = 0;
  // Building and the first layout need a new screen each time.
  sample(scenario, "build", 0, [&] {
    Scene scene;
    const auto start = Clock::now();
    scenario.build(scene);
    const auto time = microseconds(Clock::now() - start);
    nodes = scene.nodes.size();
    return time;
  });
  sample(scenario, "first layout", nodes, [&] {
    Scene scene;
    scenario.build(scene);
    measured = 0;
    framed = 0;
    const auto start = Clock::now();
    layout(scene);
    return microseconds(Clock::now() - start);
  });

  Scene scene;
  scenario.build(scene);
  layout(scene);
  sample(scenario, "nothing changed", nodes, [&] {
    const auto start = Clock::now();
    layout(scene);
    return microseconds(Clock::now() - start);
  });
  // One view changes, somewhere different each time: a text gets longer or shorter, as when a message
  // is edited, or on a screen with no text a tile changes width.
  size_t turn = 0;
  std::vector<bool> narrowed;
  sample(scenario, "one view changed", nodes, [&] {
    const size_t pick = turn * 7919;
    ++turn;
    if (!scene.texts.empty()) {
      const size_t index = pick % scene.texts.size();
      auto& text = scene.texts[index];
      text.characters = text.characters > 40 ? 12.f : 96.f;
      NLMarkDirty(scene.textNodes[index]);
    } else {
      const size_t index = 1 + pick % (scene.nodes.size() - 1);
      narrowed.resize(scene.nodes.size());
      narrowed[index] = !narrowed[index];
      NLSetWidth(scene.nodes[index], narrowed[index] ? 60.f : 94.f, NLPoint);
    }
    const auto start = Clock::now();
    layout(scene);
    return microseconds(Clock::now() - start);
  });
  // The window changes width, as when the phone turns.
  bool wide = false;
  sample(scenario, "viewport resized", nodes, [&] {
    wide = !wide;
    const auto start = Clock::now();
    layout(scene, wide ? 430.f : phoneWidth, wide ? 932.f : phoneHeight);
    return microseconds(Clock::now() - start);
  });
}

void printFrames(const Scenario& scenario) {
  Scene scene;
  scenario.build(scene);
  layout(scene);
  std::printf("[");
  for (size_t index = 0; index < scene.nodes.size(); ++index) {
    const NLFrame frame = NLGetFrame(scene.nodes[index]);
    std::printf("%s[%g,%g,%g,%g]", index == 0 ? "" : ",", frame.x, frame.y, frame.width, frame.height);
  }
  std::printf("]\n");
}

} // namespace

int main(int argc, char** argv) {
  const auto all = scenarios();
  if (argc == 3 && std::strcmp(argv[1], "--frames") == 0) {
    for (const auto& scenario : all) {
      if (scenario.name == argv[2]) {
        printFrames(scenario);
        return 0;
      }
    }
    std::fprintf(stderr, "No scenario named %s\n", argv[2]);
    return 1;
  }
  for (const auto& scenario : all) {
    if (argc == 2 && scenario.name != argv[1])
      continue;
    bench(scenario);
  }
  return 0;
}
