#ifndef RTVLAS_CPP_HPP
#define RTVLAS_CPP_HPP

#include <stdexcept>

#include "rtvlas_native.h"

namespace rtvlas {

class Engine {
 public:
  Engine() : raw_(rtvlas_engine_create()) {
    if (raw_ == nullptr) {
      throw std::runtime_error("failed to create RTVLAS engine");
    }
  }

  Engine(const Engine&) = delete;
  Engine& operator=(const Engine&) = delete;

  Engine(Engine&& other) noexcept : raw_(other.raw_) { other.raw_ = nullptr; }

  Engine& operator=(Engine&& other) noexcept {
    if (this != &other) {
      if (raw_ != nullptr) {
        rtvlas_engine_destroy(raw_);
      }
      raw_ = other.raw_;
      other.raw_ = nullptr;
    }
    return *this;
  }

  ~Engine() {
    if (raw_ != nullptr) {
      rtvlas_engine_destroy(raw_);
    }
  }

  RtvlasFrameOutput Process(const RtvlasFrameInput& frame,
                            const RtvlasPlatformLimits& limits = rtvlas_default_limits()) {
    RtvlasFrameOutput output{};
    const uint32_t status = rtvlas_engine_process(raw_, &frame, &limits, &output);
    if (status != RTVLAS_STATUS_OK) {
      throw std::runtime_error("rtvlas_engine_process failed");
    }
    return output;
  }

 private:
  RtvlasEngine* raw_;
};

}  // namespace rtvlas

#endif
