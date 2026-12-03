// The screens the benchmark lays out.
#pragma once

#include "scene.hpp"

#include <functional>
#include <string>
#include <vector>

namespace bench {

struct Screen {
  std::string name;
  std::string description;
  std::function<void(Scene&)> build;
};

const std::vector<Screen>& screens();

} // namespace bench
