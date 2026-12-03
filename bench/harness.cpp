// The same screens and interactions, laid out by whichever NitroUI layout provider this is linked with.
//
// Everything goes through nitro-ui-layout's C functions in the order NitroUI's renderer calls them:
// create a node, set its styles, insert it, then solve and apply. Every node has a view that is given
// its frame, and every text measures itself.
//
//   bench-<engine> [--text coretext|fake] [--seconds S] [--operation O] [--screen S]...
//                                                                    times each operation: JSON lines
//   bench-<engine> --frames <screen> [--text ...]                    every node's frame after one layout
//   bench-<engine> --check <screen> [--text ...]                     every node's frame after each change
//   bench-<engine> --memory [--text ...] [--screen S]...             the memory each screen takes
//   bench-<engine> --list                                            the screens' names

#include "scene.hpp"
#include "screens.hpp"

#include <malloc/malloc.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <functional>
#include <string>
#include <vector>

#ifndef ENGINE
#define ENGINE "unknown"
#endif

namespace bench {
namespace {

using Clock = std::chrono::steady_clock;

double secondsPerOperation = 0.5;
// The one operation to time, or every operation if empty.
std::string onlyOperation;

const char* textModeName() {
  return textMode == TextMode::CoreText ? "coretext" : "fake";
}

void prepare(Scene& scene) {
  for (auto& text : scene.texts)
    text.prepare();
}

void layout(Scene& scene, float width = phoneWidth, float height = phoneHeight) {
  NLSolve(scene.root, width, height);
  NLApplyLayout(scene.root);
}

// Times one run of an operation. Only what runs between start and stop counts, and so do only the
// measurements made and frames given then.
class Timer {
public:
  void start() {
    measurements = 0;
    framesGiven = 0;
    began = Clock::now();
  }

  void stop() {
    elapsed = std::chrono::duration<double, std::micro>(Clock::now() - began).count();
    measured = measurements;
    framed = framesGiven;
  }

  double elapsed = 0;
  long measured = 0;
  long framed = 0;

private:
  Clock::time_point began;
};

// Runs `step` until it has enough runs or has used its time, and prints what it measured.
template <typename Step>
void sample(const Screen& screen, const char* operation, size_t nodes, Step step) {
  if (!onlyOperation.empty() && onlyOperation != operation)
    return;
  std::vector<double> times;
  long measured = 0;
  long framed = 0;
  const auto deadline = Clock::now() + std::chrono::duration<double>(secondsPerOperation);
  while (times.size() < 10 || (times.size() < 300 && Clock::now() < deadline)) {
    Timer timer;
    step(timer, times.size());
    times.push_back(timer.elapsed);
    measured += timer.measured;
    framed += timer.framed;
  }
  const double runs = static_cast<double>(times.size());
  std::sort(times.begin(), times.end());
  const auto at = [&times](double share) { return times[static_cast<size_t>(share * (times.size() - 1))]; };
  std::printf("{\"engine\":\"%s\",\"text\":\"%s\",\"screen\":\"%s\",\"operation\":\"%s\",\"nodes\":%zu,"
              "\"runs\":%zu,\"median_us\":%.3f,\"p10_us\":%.3f,\"p90_us\":%.3f,"
              "\"measures_per_run\":%.2f,\"frames_per_run\":%.2f}\n",
              ENGINE, textModeName(), screen.name.c_str(), operation, nodes, times.size(), at(0.5), at(0.1),
              at(0.9), measured / runs, framed / runs);
  std::fflush(stdout);
}

// Puts a removed item back at `index` in the screen's list.
void putBack(Scene& scene, NLNodeRef item, size_t index) {
  if (index + 1 >= scene.items.size()) {
    NLAppendChild(scene.list, item);
    return;
  }
  NLInsertBefore(scene.list, item, scene.items[index + 1]);
}

// A position in a list: different each run and for each salt, the same in every engine.
size_t pick(size_t run, size_t salt, size_t count) {
  return (run * 7919 + salt * 104729) % count;
}

void timeScreen(const Screen& screen) {
  size_t nodes = 0;
  {
    Scene scene;
    screen.build(scene);
    nodes = scene.nodes.size();
  }

  sample(screen, "build", nodes, [&](Timer& timer, size_t) {
    Scene scene;
    timer.start();
    screen.build(scene);
    timer.stop();
  });
  sample(screen, "first layout", nodes, [&](Timer& timer, size_t) {
    Scene scene;
    screen.build(scene);
    prepare(scene);
    timer.start();
    layout(scene);
    timer.stop();
  });
  sample(screen, "teardown", nodes, [&](Timer& timer, size_t) {
    Scene scene;
    screen.build(scene);
    prepare(scene);
    layout(scene);
    timer.start();
    scene.destroy();
    timer.stop();
  });

  Scene scene;
  screen.build(scene);
  prepare(scene);
  layout(scene);

  sample(screen, "nothing changed", nodes, [&](Timer& timer, size_t) {
    timer.start();
    layout(scene);
    timer.stop();
  });

  // A text gets longer or shorter somewhere different each time, as when a message is edited.
  if (!scene.texts.empty()) {
    sample(screen, "text edited", nodes, [&](Timer& timer, size_t run) {
      const size_t index = pick(run, 1, scene.texts.size());
      Text& text = scene.texts[index];
      text.set(text.length() > 40 ? 12 : 96);
      text.prepare();
      timer.start();
      NLMarkDirty(scene.textNodes[index]);
      layout(scene);
      timer.stop();
    });
  }

  // The bar at the top grows a point a frame, as a collapsing header does while the list scrolls.
  if (scene.header != nullptr) {
    const float height = NLGetFrame(scene.header).height;
    sample(screen, "header animated", nodes, [&](Timer& timer, size_t run) {
      timer.start();
      NLSetHeight(scene.header, height + static_cast<float>(run % 40 + 1), NLPoint);
      layout(scene);
      timer.stop();
    });
    NLSetHeight(scene.header, height, NLPoint);
    layout(scene);
  }

  // The keyboard comes up and goes down again, which takes 336 points of the window's height.
  sample(screen, "keyboard toggled", nodes, [&](Timer& timer, size_t run) {
    const bool shown = run % 2 == 0;
    timer.start();
    layout(scene, phoneWidth, shown ? phoneHeight - 336.f : phoneHeight);
    timer.stop();
  });
  layout(scene);

  // The phone turns on its side, and back.
  sample(screen, "rotated", nodes, [&](Timer& timer, size_t run) {
    const bool landscape = run % 2 == 0;
    timer.start();
    layout(scene, landscape ? phoneHeight : phoneWidth, landscape ? phoneWidth : phoneHeight);
    timer.stop();
  });
  layout(scene);

  if (scene.list == nullptr || scene.items.size() < 2)
    return;
  auto& items = scene.items;

  // An item collapses, as a section does when it's closed.
  sample(screen, "item hidden", nodes, [&](Timer& timer, size_t run) {
    NLNodeRef item = items[pick(run, 2, items.size())];
    timer.start();
    NLSetHidden(item, true);
    layout(scene);
    timer.stop();
    NLSetHidden(item, false);
    layout(scene);
  });

  // An item moves somewhere else in the list, as when it's reordered.
  sample(screen, "item moved", nodes, [&](Timer& timer, size_t run) {
    const size_t from = pick(run, 3, items.size());
    size_t to = pick(run, 4, items.size());
    if (to == from)
      to = (to + 1) % items.size();
    NLNodeRef item = items[from];
    NLNodeRef before = items[to];
    timer.start();
    NLInsertBefore(scene.list, item, before);
    layout(scene);
    timer.stop();
    items.erase(items.begin() + static_cast<std::ptrdiff_t>(from));
    items.insert(std::find(items.begin(), items.end(), before), item);
  });

  // An item is deleted, then put back where it was.
  sample(screen, "item removed", nodes, [&](Timer& timer, size_t run) {
    const size_t index = pick(run, 5, items.size());
    NLNodeRef item = items[index];
    timer.start();
    NLRemoveChild(scene.list, item);
    layout(scene);
    timer.stop();
    putBack(scene, item, index);
    layout(scene);
  });

  // A new item arrives somewhere in the list, then goes again.
  std::vector<NLNodeRef> spare;
  for (int extra = 0; extra < 4; ++extra)
    spare.push_back(scene.item(scene, static_cast<int>(items.size()) + extra));
  prepare(scene);
  sample(screen, "item inserted", nodes, [&](Timer& timer, size_t run) {
    NLNodeRef item = spare[run % spare.size()];
    NLNodeRef before = items[pick(run, 6, items.size())];
    timer.start();
    NLInsertBefore(scene.list, item, before);
    layout(scene);
    timer.stop();
    NLRemoveChild(scene.list, item);
    layout(scene);
  });
}

size_t bytesInUse() {
  malloc_statistics_t statistics;
  malloc_zone_statistics(nullptr, &statistics);
  return statistics.size_in_use;
}

// What a laid-out screen holds in memory. A first screen is built and thrown away beforehand, so
// what's made once and kept (fonts, the allocator's own state) isn't counted.
void memory(const Screen& screen) {
  {
    Scene scene;
    screen.build(scene);
    prepare(scene);
    layout(scene);
  }
  const size_t before = bytesInUse();
  Scene scene;
  screen.build(scene);
  prepare(scene);
  layout(scene);
  const size_t bytes = bytesInUse() - before;
  std::printf("{\"engine\":\"%s\",\"text\":\"%s\",\"screen\":\"%s\",\"operation\":\"memory\",\"nodes\":%zu,"
              "\"bytes\":%zu}\n",
              ENGINE, textModeName(), screen.name.c_str(), scene.nodes.size(), bytes);
  std::fflush(stdout);
}

// A frame's edge as JSON: a node that was never laid out has none.
void printEdge(float value, const char* after) {
  if (!std::isfinite(value)) {
    std::printf("null%s", after);
    return;
  }
  std::printf("%g%s", value, after);
}

// Whether `node` is in the tree under `root`: a node that was taken out keeps whatever frame it had.
bool attached(NLNodeRef node, NLNodeRef root) {
  for (NLNodeRef current = node; current != nullptr; current = NLParent(current)) {
    if (current == root)
      return true;
  }
  return false;
}

// Every node's frame, as a JSON array of [x, y, width, height]. A node that isn't in the tree has none.
void printFramesOf(const Scene& scene) {
  std::printf("[");
  for (size_t index = 0; index < scene.nodes.size(); ++index) {
    NLNodeRef node = scene.nodes[index];
    std::printf("%s[", index == 0 ? "" : ",");
    if (!attached(node, scene.root)) {
      std::printf("null,null,null,null]");
      continue;
    }
    const NLFrame frame = NLGetFrame(node);
    printEdge(frame.x, ",");
    printEdge(frame.y, ",");
    printEdge(frame.width, ",");
    printEdge(frame.height, "]");
  }
  std::printf("]\n");
}

void printFrames(const Screen& screen) {
  Scene scene;
  screen.build(scene);
  prepare(scene);
  layout(scene);
  printFramesOf(scene);
}

// A screen ready to be checked: built, with a spare item for its list, and its texts prepared.
struct Checked {
  explicit Checked(const Screen& screen) {
    screen.build(scene);
    if (scene.list != nullptr && scene.item)
      spare = scene.item(scene, static_cast<int>(scene.items.size()));
    prepare(scene);
  }
  Scene scene;
  NLNodeRef spare = nullptr;
};

// A change the check makes, and the window it's laid out in after it.
struct Step {
  std::string name;
  std::function<void(Checked&)> change;
  float width = phoneWidth;
  float height = phoneHeight;
};

// The changes the check makes to a screen, in order, as the timed operations make them. A header that
// grows by half a point moves the list a fraction of a pixel, which the timed operations never do.
std::vector<Step> stepsFor(const Screen& screen) {
  Checked probe(screen);
  layout(probe.scene);
  const float header = probe.scene.header == nullptr ? 0.f : NLGetFrame(probe.scene.header).height;
  const size_t texts = probe.scene.texts.size();
  const size_t items = probe.scene.items.size();
  const auto grow = [header](float by) {
    return [header, by](Checked& checked) { NLSetHeight(checked.scene.header, header + by, NLPoint); };
  };
  const auto nothing = [](Checked&) {};

  std::vector<Step> steps{{"first layout", nothing}};
  if (probe.scene.header != nullptr) {
    steps.push_back({"header grown by whole points", grow(7.f)});
    steps.push_back({"header grown by half a point", grow(7.5f)});
    steps.push_back({"header grown by a pixel", grow(1.f / 3.f)});
    steps.push_back({"header back", grow(0.f)});
  }
  steps.push_back({"keyboard shown", nothing, phoneWidth, phoneHeight - 336.f});
  steps.push_back({"keyboard hidden", nothing});
  steps.push_back({"rotated", nothing, phoneHeight, phoneWidth});
  steps.push_back({"rotated back", nothing});
  if (texts > 0) {
    steps.push_back({"text edited", [index = pick(1, 1, texts)](Checked& checked) {
                       checked.scene.texts[index].set(96);
                       checked.scene.texts[index].prepare();
                       NLMarkDirty(checked.scene.textNodes[index]);
                     }});
  }
  if (probe.scene.list == nullptr || items < 3)
    return steps;
  const size_t hidden = pick(1, 2, items);
  steps.push_back({"item hidden", [hidden](Checked& checked) { NLSetHidden(checked.scene.items[hidden], true); }});
  steps.push_back({"item shown", [hidden](Checked& checked) { NLSetHidden(checked.scene.items[hidden], false); }});
  steps.push_back({"item moved", [moved = pick(1, 3, items)](Checked& checked) {
                     NLInsertBefore(checked.scene.list, checked.scene.items[moved], checked.scene.items.front());
                   }});
  steps.push_back({"item removed", [](Checked& checked) {
                     NLRemoveChild(checked.scene.list, checked.scene.items.back());
                   }});
  steps.push_back({"item put back", [](Checked& checked) {
                     NLAppendChild(checked.scene.list, checked.scene.items.back());
                   }});
  steps.push_back({"item inserted", [before = pick(1, 6, items)](Checked& checked) {
                     NLInsertBefore(checked.scene.list, checked.spare, checked.scene.items[before]);
                   }});
  return steps;
}

// Changes a screen step by step, laying it out after each, and prints every node's frame then:
// `step <name> [frames]`. Then, for each step, lays out a new copy of the screen with every change up
// to that step made at once: `fresh <name> [frames]`. A layout that's redone in part should give the
// frames a fresh one gives, and what every engine gives afresh should be the same.
void checkScreen(const Screen& screen) {
  const std::vector<Step> steps = stepsFor(screen);
  Checked checked(screen);
  for (const Step& step : steps) {
    step.change(checked);
    layout(checked.scene, step.width, step.height);
    std::printf("step %s ", step.name.c_str());
    printFramesOf(checked.scene);
  }
  for (size_t last = 0; last < steps.size(); ++last) {
    Checked fresh(screen);
    for (size_t index = 0; index <= last; ++index)
      steps[index].change(fresh);
    layout(fresh.scene, steps[last].width, steps[last].height);
    std::printf("fresh %s ", steps[last].name.c_str());
    printFramesOf(fresh.scene);
  }
}

const Screen* find(const std::string& name) {
  for (const auto& screen : screens()) {
    if (screen.name == name)
      return &screen;
  }
  std::fprintf(stderr, "No screen named %s\n", name.c_str());
  return nullptr;
}

[[noreturn]] void unreachable(const char* what) {
  std::fprintf(stderr, "Unreachable: %s\n", what);
  std::abort();
}

enum class Mode { Time, Frames, Check, Memory, List };

struct Options {
  Mode mode = Mode::Time;
  std::string framesOf;
  std::vector<std::string> screens;
};

// Reads the option at `index` into `options`, and returns the index of the next one.
int readOption(Options& options, int index, int count, char** arguments) {
  const std::string argument = arguments[index];
  const bool hasValue = index + 1 < count;
  if (argument == "--text" && hasValue) {
    textMode = std::strcmp(arguments[index + 1], "fake") == 0 ? TextMode::Fake : TextMode::CoreText;
    return index + 2;
  }
  if (argument == "--seconds" && hasValue) {
    secondsPerOperation = std::atof(arguments[index + 1]);
    return index + 2;
  }
  if (argument == "--screen" && hasValue) {
    options.screens.push_back(arguments[index + 1]);
    return index + 2;
  }
  if (argument == "--operation" && hasValue) {
    onlyOperation = arguments[index + 1];
    return index + 2;
  }
  if (argument == "--frames" && hasValue) {
    options.mode = Mode::Frames;
    options.framesOf = arguments[index + 1];
    return index + 2;
  }
  if (argument == "--check" && hasValue) {
    options.mode = Mode::Check;
    options.framesOf = arguments[index + 1];
    return index + 2;
  }
  if (argument == "--memory") {
    options.mode = Mode::Memory;
    return index + 1;
  }
  if (argument == "--list") {
    options.mode = Mode::List;
    return index + 1;
  }
  if (argument.rfind("--", 0) == 0) {
    std::fprintf(stderr, "Unknown option %s, or it needs a value\n", argument.c_str());
    std::exit(2);
  }
  options.screens.push_back(argument);
  return index + 1;
}

// Runs `each` for the chosen screens, or for every screen if none was chosen.
template <typename Each>
int forScreens(const Options& options, Each each) {
  for (const auto& name : options.screens) {
    if (find(name) == nullptr)
      return 1;
  }
  for (const auto& screen : screens()) {
    const bool chosen = options.screens.empty() ||
                        std::find(options.screens.begin(), options.screens.end(), screen.name) != options.screens.end();
    if (chosen)
      each(screen);
  }
  return 0;
}

int listScreens() {
  for (const auto& screen : screens())
    std::printf("%s\t%s\n", screen.name.c_str(), screen.description.c_str());
  return 0;
}

int framesOf(const std::string& name) {
  const Screen* screen = find(name);
  if (screen == nullptr)
    return 1;
  printFrames(*screen);
  return 0;
}

int check(const std::string& name) {
  const Screen* screen = find(name);
  if (screen == nullptr)
    return 1;
  checkScreen(*screen);
  return 0;
}

int run(const Options& options) {
  if (options.mode == Mode::List)
    return listScreens();
  if (options.mode == Mode::Frames)
    return framesOf(options.framesOf);
  if (options.mode == Mode::Check)
    return check(options.framesOf);
  if (options.mode == Mode::Memory)
    return forScreens(options, memory);
  if (options.mode == Mode::Time)
    return forScreens(options, timeScreen);
  unreachable("a mode with no runner");
}

} // namespace
} // namespace bench

int main(int argc, char** argv) {
  bench::Options options;
  for (int index = 1; index < argc;)
    index = bench::readOption(options, index, argc, argv);
  return bench::run(options);
}
