// Screens like an app's, and a few that stress one part of a layout engine. Each is built only from
// NitroUI's layout calls, and each one with a list can build another item for it.

#include "screens.hpp"

namespace bench {

namespace {

constexpr float hairline = 1.f / scale;

NLNodeRef screenRoot(Scene& scene) {
  scene.root = scene.add(nullptr, [](NLNodeRef node) { NLSetPadding(node, NLTop, 47.f, NLPoint); });
  return scene.root;
}

// A list that fills the space between the bars and scrolls.
NLNodeRef scroller(Scene& scene, NLNodeRef parent) {
  return scene.add(parent, [](NLNodeRef node) {
    flex(node);
    NLSetOverflow(node, NLOverflowScroll);
  });
}

void row(NLNodeRef node) {
  NLSetFlexDirection(node, NLRow);
  NLSetAlignItems(node, NLAlignCenter);
}

void square(Scene& scene, NLNodeRef parent, float side) {
  scene.add(parent, [side](NLNodeRef node) { size(node, side, side); });
}

void tabBar(Scene& scene, NLNodeRef parent) {
  NLNodeRef tabs = scene.add(parent, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 83.f, NLPoint);
    NLSetPadding(node, NLBottom, 34.f, NLPoint);
    NLSetJustifyContent(node, NLJustifySpaceAround);
    NLSetBorder(node, NLTop, hairline);
  });
  for (int tab = 0; tab < 4; ++tab) {
    NLNodeRef item = scene.add(tabs, [](NLNodeRef node) {
      NLSetAlignItems(node, NLAlignCenter);
      NLSetRowGap(node, 2.f, NLPoint);
    });
    square(scene, item, 24.f);
    scene.text(item, 6);
  }
}

// A social feed: avatars, names, wrapped text, some photos and a row of actions on each card.
NLNodeRef feedCard(Scene& scene, int index) {
  NLNodeRef card = scene.add(nullptr, [](NLNodeRef node) {
    padding(node, 12.f, 12.f);
    border(node, 1.f);
    NLSetRowGap(node, 8.f, NLPoint);
  });
  NLNodeRef top = scene.add(card, [](NLNodeRef node) {
    row(node);
    NLSetColumnGap(node, 8.f, NLPoint);
  });
  square(scene, top, 40.f);
  NLNodeRef names = scene.add(top, [](NLNodeRef node) {
    NLSetFlexGrow(node, 1.f);
    NLSetFlexShrink(node, 1.f);
  });
  scene.text(names, 18);
  scene.text(names, 12);
  scene.text(top, 3);
  scene.text(card, 60 + (index * 37) % 140);
  if (index % 3 == 0) {
    scene.add(card, [](NLNodeRef node) {
      NLSetWidth(node, 100.f, NLPercent);
      NLSetAspectRatio(node, 16.f / 9.f);
    });
  }
  NLNodeRef actions = scene.add(card, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetJustifyContent(node, NLJustifySpaceBetween);
  });
  for (int action = 0; action < 4; ++action) {
    NLNodeRef item = scene.add(actions, [](NLNodeRef node) {
      row(node);
      NLSetColumnGap(node, 4.f, NLPoint);
    });
    square(scene, item, 18.f);
    scene.text(item, 1 + (index + action) % 4);
  }
  return card;
}

void feed(Scene& scene, int cards) {
  NLNodeRef root = screenRoot(scene);
  scene.header = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 56.f, NLPoint);
    padding(node, 0.f, 16.f);
    NLSetColumnGap(node, 12.f, NLPoint);
  });
  square(scene, scene.header, 32.f);
  scene.text(scene.header, 14, [](NLNodeRef node) { NLSetFlexGrow(node, 1.f); });
  square(scene, scene.header, 32.f);
  scene.list = scene.add(scroller(scene, root), [](NLNodeRef node) {
    padding(node, 12.f, 12.f);
    NLSetRowGap(node, 12.f, NLPoint);
  });
  scene.item = feedCard;
  fill(scene, cards);
  tabBar(scene, root);
}

// A conversation: bubbles at most three quarters wide on either side, a day marker now and then,
// reactions pinned to the bubble's corner, and a growing input field.
NLNodeRef chatMessage(Scene& scene, int index) {
  const bool mine = index % 3 != 0;
  NLNodeRef message = scene.add(nullptr, [](NLNodeRef node) { NLSetRowGap(node, 6.f, NLPoint); });
  if (index % 20 == 0) {
    NLNodeRef marker = scene.add(message, [](NLNodeRef node) {
      NLSetAlignSelf(node, NLAlignCenter);
      padding(node, 4.f, 10.f);
      border(node, hairline);
    });
    scene.text(marker, 10);
  }
  NLNodeRef line = scene.add(message, [mine](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetAlignItems(node, NLAlignEnd);
    NLSetColumnGap(node, 8.f, NLPoint);
    NLSetJustifyContent(node, mine ? NLJustifyEnd : NLJustifyStart);
  });
  if (!mine)
    square(scene, line, 28.f);
  NLNodeRef bubble = scene.add(line, [](NLNodeRef node) {
    NLSetMaxWidth(node, 75.f, NLPercent);
    NLSetFlexShrink(node, 1.f);
    padding(node, 8.f, 12.f);
    border(node, 1.f);
    NLSetRowGap(node, 2.f, NLPoint);
  });
  scene.text(bubble, 8 + (index * 53) % 220);
  NLNodeRef meta = scene.add(bubble, [](NLNodeRef node) {
    row(node);
    NLSetJustifyContent(node, NLJustifyEnd);
    NLSetColumnGap(node, 4.f, NLPoint);
  });
  scene.text(meta, 5);
  if (mine)
    scene.add(meta, [](NLNodeRef node) { size(node, 16.f, 11.f); });
  if (index % 7 == 3) {
    NLNodeRef reaction = scene.add(bubble, [](NLNodeRef node) {
      NLSetPositionType(node, NLAbsolute);
      NLSetInset(node, NLBottom, -12.f, NLPoint);
      NLSetInset(node, NLRight, 8.f, NLPoint);
      row(node);
      padding(node, 2.f, 6.f);
      border(node, 1.f);
      NLSetColumnGap(node, 2.f, NLPoint);
    });
    square(scene, reaction, 14.f);
    scene.text(reaction, 1);
  }
  return message;
}

void chat(Scene& scene, int messages) {
  NLNodeRef root = screenRoot(scene);
  scene.header = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 56.f, NLPoint);
    padding(node, 0.f, 12.f);
    NLSetColumnGap(node, 10.f, NLPoint);
    NLSetBorder(node, NLBottom, hairline);
  });
  square(scene, scene.header, 24.f);
  square(scene, scene.header, 36.f);
  NLNodeRef names = scene.add(scene.header, [](NLNodeRef node) { flex(node); });
  scene.text(names, 14);
  scene.text(names, 9);
  square(scene, scene.header, 24.f);
  square(scene, scene.header, 24.f);
  scene.list = scene.add(scroller(scene, root), [](NLNodeRef node) {
    padding(node, 12.f, 12.f);
    NLSetRowGap(node, 10.f, NLPoint);
  });
  scene.item = chatMessage;
  fill(scene, messages);
  NLNodeRef composer = scene.add(root, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetAlignItems(node, NLAlignEnd);
    padding(node, 8.f, 12.f, 34.f, 12.f);
    NLSetColumnGap(node, 8.f, NLPoint);
    NLSetBorder(node, NLTop, hairline);
  });
  square(scene, composer, 28.f);
  NLNodeRef field = scene.add(composer, [](NLNodeRef node) {
    NLSetFlexGrow(node, 1.f);
    NLSetFlexShrink(node, 1.f);
    NLSetMinHeight(node, 36.f, NLPoint);
    NLSetMaxHeight(node, 120.f, NLPoint);
    padding(node, 8.f, 12.f);
    border(node, 1.f);
  });
  scene.text(field, 20);
  square(scene, composer, 32.f);
}

// The end of a settings row: a switch, or a value and a chevron.
void settingsControl(Scene& scene, NLNodeRef body, int position) {
  if (position % 4 == 1) {
    scene.add(body, [](NLNodeRef node) { size(node, 51.f, 31.f); });
    return;
  }
  scene.text(body, 3 + position % 6);
  scene.add(body, [](NLNodeRef node) { size(node, 8.f, 13.f); });
}

// Settings: grouped rows with icons, titles, some subtitles, values or switches, and chevrons.
NLNodeRef settingsSection(Scene& scene, int index) {
  NLNodeRef section = scene.add(nullptr);
  scene.text(section, 10 + index % 3 * 4, [](NLNodeRef node) {
    NLSetMargin(node, NLTop, 24.f, NLPoint);
    NLSetMargin(node, NLLeft, 32.f, NLPoint);
    NLSetMargin(node, NLBottom, 6.f, NLPoint);
  });
  NLNodeRef group = scene.add(section, [](NLNodeRef node) {
    NLSetMargin(node, NLLeft, 16.f, NLPoint);
    NLSetMargin(node, NLRight, 16.f, NLPoint);
  });
  const int rows = 3 + (index * 5) % 5;
  for (int position = 0; position < rows; ++position) {
    const bool last = position == rows - 1;
    NLNodeRef line = scene.add(group, [](NLNodeRef node) {
      row(node);
      NLSetMinHeight(node, 44.f, NLPoint);
      NLSetPadding(node, NLLeft, 16.f, NLPoint);
      NLSetColumnGap(node, 12.f, NLPoint);
    });
    square(scene, line, 29.f);
    NLNodeRef body = scene.add(line, [last](NLNodeRef node) {
      row(node);
      NLSetFlexGrow(node, 1.f);
      NLSetFlexShrink(node, 1.f);
      NLSetAlignSelf(node, NLAlignStretch);
      NLSetPadding(node, NLRight, 16.f, NLPoint);
      NLSetColumnGap(node, 8.f, NLPoint);
      if (!last)
        NLSetBorder(node, NLBottom, hairline);
    });
    NLNodeRef labels = scene.add(body, [](NLNodeRef node) {
      NLSetFlexGrow(node, 1.f);
      NLSetFlexShrink(node, 1.f);
      padding(node, 11.f, 0.f);
    });
    scene.text(labels, 8 + (position * 7) % 16);
    if (position % 3 == 0)
      scene.text(labels, 34);
    settingsControl(scene, body, position);
  }
  if (index % 2 == 0) {
    scene.text(section, 90, [](NLNodeRef node) {
      NLSetMargin(node, NLTop, 6.f, NLPoint);
      NLSetMargin(node, NLLeft, 32.f, NLPoint);
      NLSetMargin(node, NLRight, 32.f, NLPoint);
    });
  }
  return section;
}

void settings(Scene& scene, int sections) {
  NLNodeRef root = screenRoot(scene);
  scene.header = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 44.f, NLPoint);
    padding(node, 0.f, 16.f);
  });
  scene.text(scene.header, 8);
  NLNodeRef search = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 36.f, NLPoint);
    NLSetMargin(node, NLLeft, 16.f, NLPoint);
    NLSetMargin(node, NLRight, 16.f, NLPoint);
    padding(node, 0.f, 8.f);
    NLSetColumnGap(node, 6.f, NLPoint);
  });
  square(scene, search, 16.f);
  scene.text(search, 6, [](NLNodeRef node) { NLSetFlexGrow(node, 1.f); });
  scene.list = scene.add(scroller(scene, root), [](NLNodeRef node) { NLSetPadding(node, NLBottom, 34.f, NLPoint); });
  scene.item = settingsSection;
  fill(scene, sections);
}

// A shop: two products a row, square photos with a sale badge and a heart pinned over them, a title of
// at most two lines, prices and a star rating.
NLNodeRef product(Scene& scene, int index) {
  NLNodeRef cell = scene.add(nullptr, [](NLNodeRef node) {
    NLSetWidth(node, 50.f, NLPercent);
    padding(node, 0.f, 4.f);
  });
  NLNodeRef card = scene.add(cell, [](NLNodeRef node) { border(node, 1.f); });
  NLNodeRef photo = scene.add(card, [](NLNodeRef node) {
    NLSetWidth(node, 100.f, NLPercent);
    NLSetAspectRatio(node, 1.f);
  });
  if (index % 5 == 0) {
    NLNodeRef badge = scene.add(photo, [](NLNodeRef node) {
      NLSetPositionType(node, NLAbsolute);
      NLSetInset(node, NLTop, 8.f, NLPoint);
      NLSetInset(node, NLLeft, 8.f, NLPoint);
      padding(node, 2.f, 6.f);
    });
    scene.text(badge, 4);
  }
  scene.add(photo, [](NLNodeRef node) {
    NLSetPositionType(node, NLAbsolute);
    NLSetInset(node, NLTop, 8.f, NLPoint);
    NLSetInset(node, NLRight, 8.f, NLPoint);
    size(node, 28.f, 28.f);
  });
  NLNodeRef info = scene.add(card, [](NLNodeRef node) {
    padding(node, 8.f, 8.f);
    NLSetRowGap(node, 4.f, NLPoint);
  });
  scene.text(info, 20 + (index * 29) % 40, [](NLNodeRef node) { NLSetMaxHeight(node, 40.f, NLPoint); });
  NLNodeRef prices = scene.add(info, [](NLNodeRef node) {
    row(node);
    NLSetColumnGap(node, 6.f, NLPoint);
  });
  scene.text(prices, 6);
  if (index % 3 == 0)
    scene.text(prices, 6);
  NLNodeRef rating = scene.add(info, [](NLNodeRef node) {
    row(node);
    NLSetColumnGap(node, 2.f, NLPoint);
  });
  for (int star = 0; star < 5; ++star)
    square(scene, rating, 12.f);
  scene.text(rating, 4);
  return cell;
}

void shop(Scene& scene, int products) {
  NLNodeRef root = screenRoot(scene);
  scene.header = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 52.f, NLPoint);
    padding(node, 8.f, 16.f);
    NLSetColumnGap(node, 8.f, NLPoint);
  });
  NLNodeRef field = scene.add(scene.header, [](NLNodeRef node) {
    row(node);
    NLSetFlexGrow(node, 1.f);
    NLSetHeight(node, 36.f, NLPoint);
    padding(node, 0.f, 10.f);
    NLSetColumnGap(node, 6.f, NLPoint);
    border(node, 1.f);
  });
  square(scene, field, 16.f);
  scene.text(field, 14, [](NLNodeRef node) { NLSetFlexShrink(node, 1.f); });
  square(scene, scene.header, 36.f);
  NLNodeRef chips = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetOverflow(node, NLOverflowScroll);
    NLSetHeight(node, 44.f, NLPoint);
    padding(node, 0.f, 16.f);
    NLSetColumnGap(node, 8.f, NLPoint);
  });
  for (int chip = 0; chip < 8; ++chip) {
    NLNodeRef pill = scene.add(chips, [](NLNodeRef node) {
      padding(node, 6.f, 12.f);
      border(node, 1.f);
    });
    scene.text(pill, 5 + chip % 5);
  }
  scene.list = scene.add(scroller(scene, root), [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetFlexWrap(node, NLWrap);
    padding(node, 8.f, 4.f);
    NLSetRowGap(node, 12.f, NLPoint);
  });
  scene.item = product;
  fill(scene, products);
  tabBar(scene, root);
}

// A dashboard: stat tiles that wrap, a bar chart in percentages, two columns side by side and a table.
NLNodeRef tableRow(Scene& scene, int index) {
  NLNodeRef line = scene.add(nullptr, [](NLNodeRef node) {
    row(node);
    padding(node, 10.f, 12.f);
    NLSetColumnGap(node, 8.f, NLPoint);
    NLSetBorder(node, NLBottom, hairline);
  });
  for (int cell = 0; cell < 4; ++cell) {
    NLNodeRef column = scene.add(line, [cell](NLNodeRef node) {
      flex(node);
      if (cell == 3)
        NLSetAlignItems(node, NLAlignEnd);
    });
    scene.text(column, 4 + (index * 3 + cell * 5) % 14);
  }
  return line;
}

void dashboard(Scene& scene, int rows) {
  NLNodeRef root = screenRoot(scene);
  scene.header = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 56.f, NLPoint);
    padding(node, 0.f, 16.f);
    NLSetJustifyContent(node, NLJustifySpaceBetween);
  });
  NLNodeRef greeting = scene.add(scene.header);
  scene.text(greeting, 14);
  scene.text(greeting, 22);
  square(scene, scene.header, 36.f);
  NLNodeRef content = scene.add(scroller(scene, root), [](NLNodeRef node) {
    padding(node, 16.f, 16.f);
    NLSetRowGap(node, 16.f, NLPoint);
  });
  NLNodeRef stats = scene.add(content, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetFlexWrap(node, NLWrap);
    NLSetColumnGap(node, 12.f, NLPoint);
    NLSetRowGap(node, 12.f, NLPoint);
  });
  for (int tile = 0; tile < 4; ++tile) {
    NLNodeRef stat = scene.add(stats, [](NLNodeRef node) {
      NLSetWidth(node, 45.f, NLPercent);
      NLSetFlexGrow(node, 1.f);
      NLSetMinWidth(node, 140.f, NLPoint);
      padding(node, 12.f, 12.f);
      border(node, 1.f);
      NLSetRowGap(node, 6.f, NLPoint);
    });
    scene.text(stat, 10);
    scene.text(stat, 6);
    NLNodeRef delta = scene.add(stat, [](NLNodeRef node) {
      row(node);
      NLSetColumnGap(node, 4.f, NLPoint);
    });
    square(scene, delta, 12.f);
    scene.text(delta, 5);
  }
  NLNodeRef chart = scene.add(content, [](NLNodeRef node) {
    padding(node, 16.f, 16.f);
    border(node, 1.f);
    NLSetRowGap(node, 12.f, NLPoint);
  });
  NLNodeRef chartHeader = scene.add(chart, [](NLNodeRef node) {
    row(node);
    NLSetJustifyContent(node, NLJustifySpaceBetween);
  });
  scene.text(chartHeader, 12);
  NLNodeRef segments = scene.add(chartHeader, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    border(node, 1.f);
  });
  for (int segment = 0; segment < 3; ++segment) {
    NLNodeRef option = scene.add(segments, [](NLNodeRef node) { padding(node, 4.f, 8.f); });
    scene.text(option, 2);
  }
  NLNodeRef bars = scene.add(chart, [](NLNodeRef node) {
    NLSetWidth(node, 100.f, NLPercent);
    NLSetAspectRatio(node, 16.f / 9.f);
    NLSetFlexDirection(node, NLRow);
    NLSetAlignItems(node, NLAlignEnd);
    NLSetJustifyContent(node, NLJustifySpaceBetween);
    padding(node, 8.f, 8.f);
  });
  for (int bar = 0; bar < 12; ++bar) {
    scene.add(bars, [bar](NLNodeRef node) {
      NLSetWidth(node, 6.f, NLPercent);
      NLSetHeight(node, static_cast<float>(20 + (bar * 37) % 80), NLPercent);
    });
  }
  NLNodeRef split = scene.add(content, [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetColumnGap(node, 12.f, NLPoint);
  });
  NLNodeRef people = scene.add(split, [](NLNodeRef node) {
    flex(node);
    padding(node, 12.f, 12.f);
    border(node, 1.f);
    NLSetRowGap(node, 10.f, NLPoint);
  });
  scene.text(people, 9);
  for (int person = 0; person < 5; ++person) {
    NLNodeRef line = scene.add(people, [](NLNodeRef node) {
      row(node);
      NLSetColumnGap(node, 8.f, NLPoint);
    });
    square(scene, line, 32.f);
    NLNodeRef names = scene.add(line, [](NLNodeRef node) { flex(node); });
    scene.text(names, 12);
    scene.text(names, 8);
    scene.text(line, 6);
  }
  NLNodeRef breakdown = scene.add(split, [](NLNodeRef node) {
    flex(node);
    padding(node, 12.f, 12.f);
    border(node, 1.f);
    NLSetRowGap(node, 10.f, NLPoint);
    NLSetAlignItems(node, NLAlignCenter);
  });
  scene.text(breakdown, 9);
  scene.add(breakdown, [](NLNodeRef node) {
    NLSetWidth(node, 70.f, NLPercent);
    NLSetAspectRatio(node, 1.f);
  });
  for (int entry = 0; entry < 4; ++entry) {
    NLNodeRef legend = scene.add(breakdown, [](NLNodeRef node) {
      row(node);
      NLSetAlignSelf(node, NLAlignStretch);
      NLSetColumnGap(node, 6.f, NLPoint);
    });
    square(scene, legend, 8.f);
    scene.text(legend, 8, [](NLNodeRef node) { flex(node); });
    scene.text(legend, 4);
  }
  NLNodeRef table = scene.add(content, [](NLNodeRef node) { border(node, 1.f); });
  NLAppendChild(table, tableRow(scene, 0));
  scene.list = scene.add(table);
  scene.item = tableRow;
  fill(scene, rows);
}

// Photos: fixed tiles wrapping four to a row.
NLNodeRef photo(Scene& scene, int) {
  return scene.add(nullptr, [](NLNodeRef node) { size(node, 94.f, 94.f); });
}

void photos(Scene& scene, int tiles) {
  NLNodeRef root = screenRoot(scene);
  scene.header = scene.add(root, [](NLNodeRef node) {
    row(node);
    NLSetHeight(node, 56.f, NLPoint);
    padding(node, 0.f, 16.f);
  });
  scene.text(scene.header, 6);
  scene.list = scene.add(scroller(scene, root), [](NLNodeRef node) {
    NLSetFlexDirection(node, NLRow);
    NLSetFlexWrap(node, NLWrap);
    padding(node, 2.f, 2.f);
    NLSetRowGap(node, 2.f, NLPoint);
    NLSetColumnGap(node, 2.f, NLPoint);
  });
  scene.item = photo;
  fill(scene, tiles);
}

// Rows and columns nested two to a level, sharing the space down to boxes a few points across.
void nest(Scene& scene, NLNodeRef parent, int depth, bool across) {
  NLNodeRef node = scene.add(parent, [across](NLNodeRef node) {
    NLSetFlexDirection(node, across ? NLRow : NLColumn);
    flex(node);
    padding(node, 0.25f, 0.25f);
  });
  if (parent == nullptr)
    scene.root = node;
  if (depth == 0)
    return;
  nest(scene, node, depth - 1, !across);
  nest(scene, node, depth - 1, !across);
}

// One view inside another, a pixel in each time at the top and left, with text at the bottom.
void chain(Scene& scene, int levels) {
  NLNodeRef node = scene.root = scene.add(nullptr);
  for (int level = 0; level < levels; ++level) {
    node = scene.add(node, [](NLNodeRef node) {
      NLSetPadding(node, NLTop, hairline, NLPoint);
      NLSetPadding(node, NLLeft, hairline, NLPoint);
    });
  }
  scene.text(node, 20);
}

} // namespace

const std::vector<Screen>& screens() {
  static const std::vector<Screen> all = {
      {"feed-10", "Social feed, 10 cards", [](Scene& scene) { feed(scene, 10); }},
      {"feed-100", "Social feed, 100 cards", [](Scene& scene) { feed(scene, 100); }},
      {"feed-1000", "Social feed, 1,000 cards", [](Scene& scene) { feed(scene, 1000); }},
      {"chat-100", "Chat, 100 messages", [](Scene& scene) { chat(scene, 100); }},
      {"chat-1000", "Chat, 1,000 messages", [](Scene& scene) { chat(scene, 1000); }},
      {"settings", "Settings, 12 sections", [](Scene& scene) { settings(scene, 12); }},
      {"shop-100", "Shop, 100 products", [](Scene& scene) { shop(scene, 100); }},
      {"shop-1000", "Shop, 1,000 products", [](Scene& scene) { shop(scene, 1000); }},
      {"dashboard", "Dashboard with a 40-row table", [](Scene& scene) { dashboard(scene, 40); }},
      {"photos-1000", "Photo grid, 1,000 tiles", [](Scene& scene) { photos(scene, 1000); }},
      {"photos-10000", "Photo grid, 10,000 tiles", [](Scene& scene) { photos(scene, 10000); }},
      {"nested-8", "Rows and columns nested 8 deep", [](Scene& scene) { nest(scene, nullptr, 8, true); }},
      {"nested-12", "Rows and columns nested 12 deep", [](Scene& scene) { nest(scene, nullptr, 12, true); }},
      {"chain-200", "A chain of views 200 deep", [](Scene& scene) { chain(scene, 200); }},
      {"chain-1000", "A chain of views 1,000 deep", [](Scene& scene) { chain(scene, 1000); }},
  };
  return all;
}

} // namespace bench
