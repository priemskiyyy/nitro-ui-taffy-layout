#include "text.hpp"

#include <CoreText/CoreText.h>

#include <algorithm>
#include <cmath>
#include <iterator>

namespace bench {

TextMode textMode = TextMode::CoreText;
long measurements = 0;

namespace {

constexpr const char* words[] = {
    "the",    "layout", "of",      "a",      "native", "view",    "is",     "measured", "by",     "its",
    "text",   "and",    "then",    "placed", "on",     "screen",  "with",   "every",    "frame",  "in",
    "time",   "for",    "people",  "who",    "scroll", "fast",    "through", "long",    "lists",  "of",
    "photos", "today",  "great",   "update", "new",    "small",   "thanks", "see",      "you",    "soon",
    "right",  "now",    "maybe",   "later",  "ok",     "yes",     "love",   "this",     "idea",   "again"};

// The screen's pixels per point: a measured size rounds up to whole pixels, as a text view's does.
constexpr float scale = 3.f;

float pixelCeil(double points) {
  return static_cast<float>(std::ceil(points * scale - 0.001) / scale);
}

std::string sentence(int characters, unsigned seed) {
  std::string result;
  unsigned state = seed * 2654435761u + 1u;
  while (static_cast<int>(result.size()) < characters) {
    state = state * 1664525u + 1013904223u;
    if (!result.empty())
      result += ' ';
    result += words[(state >> 8) % std::size(words)];
  }
  return result;
}

CTFontRef systemFont() {
  static CTFontRef font = CTFontCreateUIFontForLanguage(kCTFontUIFontSystem, 15.0, nullptr);
  return font;
}

const void* framesetterFor(const std::string& content) {
  CFStringRef string = CFStringCreateWithBytes(nullptr, reinterpret_cast<const UInt8*>(content.data()),
                                               static_cast<CFIndex>(content.size()), kCFStringEncodingUTF8, false);
  const void* keys[] = {kCTFontAttributeName};
  const void* values[] = {systemFont()};
  CFDictionaryRef attributes = CFDictionaryCreate(nullptr, keys, values, 1, &kCFTypeDictionaryKeyCallBacks,
                                                  &kCFTypeDictionaryValueCallBacks);
  CFAttributedStringRef attributed = CFAttributedStringCreate(nullptr, string, attributes);
  CTFramesetterRef framesetter = CTFramesetterCreateWithAttributedString(attributed);
  CFRelease(attributed);
  CFRelease(attributes);
  CFRelease(string);
  return framesetter;
}

} // namespace

namespace {
int texts = 0;
// With NITRO_BENCH_LOG_MEASURES set, every question a view is asked and its answer go to stderr.
const bool logMeasures = std::getenv("NITRO_BENCH_LOG_MEASURES") != nullptr;
} // namespace

Text::Text(int characters, unsigned seed) : seed(seed), id(texts++) {
  set(characters);
}

Text::~Text() {
  if (framesetter != nullptr)
    CFRelease(framesetter);
}

void Text::set(int characters) {
  content = sentence(characters, seed + static_cast<unsigned>(characters));
  if (framesetter != nullptr)
    CFRelease(framesetter);
  framesetter = nullptr;
}

void Text::prepare() {
  if (textMode == TextMode::CoreText && framesetter == nullptr)
    framesetter = framesetterFor(content);
}

namespace {

// The size a text takes at most `room` points wide: Core Text's answer, in whole pixels.
NLSize coreTextSize(Text& text, const void* framesetter, float room) {
  (void)text;
  const CGSize limit = CGSizeMake(std::isinf(room) ? CGFLOAT_MAX : room, CGFLOAT_MAX);
  const CGSize fit = CTFramesetterSuggestFrameSizeWithConstraints(static_cast<CTFramesetterRef>(framesetter),
                                                                  CFRangeMake(0, 0), nullptr, limit, nullptr);
  return {pixelCeil(fit.width), pixelCeil(fit.height)};
}

// The same, at seven points a character and eighteen a line.
NLSize fakeSize(const Text& text, float room) {
  const float natural = static_cast<float>(text.length()) * 7.f;
  const float width = std::min(natural, room);
  const float perLine = std::max(1.f, std::floor(std::max(width, 7.f) / 7.f));
  const float lines = std::max(std::ceil(static_cast<float>(text.length()) / perLine), 1.f);
  return {width, lines * 18.f};
}

// The size in one axis a view answers with, given what it was asked and what its content needs.
float answer(float asked, NLConstraintMode mode, float needed) {
  if (mode == NLMeasureExactly)
    return asked;
  if (mode == NLMeasureAtMost)
    return std::min(needed, asked);
  return needed;
}

} // namespace

NLSize measureText(void* context, float width, NLConstraintMode widthMode, float height, NLConstraintMode heightMode) {
  ++measurements;
  auto* text = static_cast<Text*>(context);
  text->prepare();
  const float room = widthMode == NLMeasureUndefined ? INFINITY : std::max(width, 0.f);
  const NLSize needed = textMode == TextMode::CoreText ? coreTextSize(*text, text->framesetter, room) : fakeSize(*text, room);
  const NLSize given = {answer(width, widthMode, needed.width), answer(height, heightMode, needed.height)};
  if (logMeasures)
    std::fprintf(stderr, "measure %d %g %d %g %d -> %g %g\n", text->id, width, widthMode, height, heightMode, given.width, given.height);
  return given;
}

} // namespace bench
