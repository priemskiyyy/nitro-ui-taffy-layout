#include "scene.hpp"

namespace bench {

long framesGiven = 0;

namespace {

void showFrame(void* context, float x, float y, float width, float height) {
  ++framesGiven;
  *static_cast<View*>(context) = {x, y, width, height};
}

} // namespace

Scene::~Scene() {
  destroy();
}

void Scene::destroy() {
  // Children were created after their parents, so they go first.
  for (auto node = nodes.rbegin(); node != nodes.rend(); ++node)
    NLDestroy(*node);
  nodes.clear();
  root = header = list = nullptr;
  items.clear();
  textNodes.clear();
}

NLNodeRef Scene::add(NLNodeRef parent, const Style& style) {
  NLNodeRef node = NLCreate(scale);
  NLSetFrameCallback(node, &views.emplace_back(), showFrame);
  if (style)
    style(node);
  if (parent != nullptr)
    NLAppendChild(parent, node);
  nodes.push_back(node);
  return node;
}

NLNodeRef Scene::text(NLNodeRef parent, int characters, const Style& style) {
  return add(parent, [&](NLNodeRef node) {
    NLSetMeasureCallback(node, &texts.emplace_back(characters, seed++), measureText);
    textNodes.push_back(node);
    if (style)
      style(node);
  });
}

void fill(Scene& scene, int count) {
  for (int index = 0; index < count; ++index) {
    NLNodeRef item = scene.item(scene, index);
    NLAppendChild(scene.list, item);
    scene.items.push_back(item);
  }
}

void size(NLNodeRef node, float width, float height) {
  NLSetWidth(node, width, NLPoint);
  NLSetHeight(node, height, NLPoint);
}

void padding(NLNodeRef node, float vertical, float horizontal) {
  padding(node, vertical, horizontal, vertical, horizontal);
}

void padding(NLNodeRef node, float top, float right, float bottom, float left) {
  NLSetPadding(node, NLTop, top, NLPoint);
  NLSetPadding(node, NLRight, right, NLPoint);
  NLSetPadding(node, NLBottom, bottom, NLPoint);
  NLSetPadding(node, NLLeft, left, NLPoint);
}

void border(NLNodeRef node, float width) {
  for (NLEdge edge : {NLLeft, NLRight, NLTop, NLBottom})
    NLSetBorder(node, edge, width);
}

void flex(NLNodeRef node) {
  NLSetFlexGrow(node, 1.f);
  NLSetFlexShrink(node, 1.f);
  NLSetFlexBasis(node, 0.f);
}

} // namespace bench
