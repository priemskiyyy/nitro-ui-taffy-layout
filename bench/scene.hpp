// A screen being laid out: its nodes, and the views and texts they belong to.
#pragma once

#include "text.hpp"

#include <NitroLayout/Layout.h>

#include <deque>
#include <functional>
#include <vector>

namespace bench {

// The screen's pixels per point, and the phone's size in points.
constexpr float scale = 3.f;
constexpr float phoneWidth = 390.f;
constexpr float phoneHeight = 844.f;

// Frames given to views since the counter was last reset.
extern long framesGiven;

struct View {
  float x = 0, y = 0, width = 0, height = 0;
};

using Style = std::function<void(NLNodeRef)>;

class Scene {
public:
  Scene() = default;
  ~Scene();
  // Destroys every node, as when the screen goes away.
  void destroy();
  Scene(const Scene&) = delete;
  Scene& operator=(const Scene&) = delete;

  // Creates a node with a view, lets `style` set it up, and then appends it to `parent` if there is one,
  // in the order NitroUI's renderer works.
  NLNodeRef add(NLNodeRef parent, const Style& style = {});
  // A node whose view shows about `characters` characters of text and measures it.
  NLNodeRef text(NLNodeRef parent, int characters, const Style& style = {});

  NLNodeRef root = nullptr;
  // A bar at the top whose height can animate, if the screen has one.
  NLNodeRef header = nullptr;
  // Where the screen's repeated items live, the items in it, and how to build another one, if the
  // screen has items.
  NLNodeRef list = nullptr;
  std::vector<NLNodeRef> items;
  std::function<NLNodeRef(Scene&, int)> item;

  std::vector<NLNodeRef> nodes;
  std::deque<Text> texts;
  std::vector<NLNodeRef> textNodes;

private:
  std::deque<View> views;
  unsigned seed = 1;
};

// Builds the screen's items into its list.
void fill(Scene& scene, int count);

// Size, padding and borders on every side.
void size(NLNodeRef node, float width, float height);
void padding(NLNodeRef node, float vertical, float horizontal);
void padding(NLNodeRef node, float top, float right, float bottom, float left);
void border(NLNodeRef node, float width);
// flex: 1, as React Native means it: grow, shrink, and start from nothing.
void flex(NLNodeRef node);

} // namespace bench
