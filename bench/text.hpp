// Text for the benchmark's screens: real words, measured the way a native text view measures them.
#pragma once

#include <NitroLayout/Layout.h>

#include <string>

namespace bench {

// How text measures itself. Core Text is what a native text view uses, so it costs what measuring costs
// in an app. Fake is seven points a character and eighteen a line, which costs nothing, so the times
// show the layout engine alone.
enum class TextMode { CoreText, Fake };

extern TextMode textMode;

// Measurements since the counter was last reset.
extern long measurements;

class Text {
public:
  // About `characters` characters of words, the same words for the same seed.
  Text(int characters, unsigned seed);
  ~Text();
  Text(const Text&) = delete;
  Text& operator=(const Text&) = delete;

  // New words, about `characters` long, as when a message is edited.
  void set(int characters);
  // Readies the text for measuring, as a text view does when it's given its content, so that work
  // isn't counted as layout.
  void prepare();
  int length() const { return static_cast<int>(content.size()); }

private:
  friend NLSize measureText(void*, float, NLConstraintMode, float, NLConstraintMode);
  unsigned seed;
  // Which text this is, in the order the screen made them: the same text on every engine.
  int id;
  std::string content;
  const void* framesetter = nullptr;
};

// The measure callback a text node is given, with its Text as the context.
NLSize measureText(void* context, float width, NLConstraintMode widthMode, float height, NLConstraintMode heightMode);

} // namespace bench
