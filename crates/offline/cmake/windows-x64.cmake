# Read by CMake builds for Windows on x64 (see `.cargo/config.toml`).
# whisper.cpp, transcribe.cpp and Tesseract build with clang-cl and Ninja so ggml compiles with
# the Haswell instruction set `crates/offline/src/cpu.rs` checks for. Setting the compiler here
# rather than globally in `CC` leaves `cc`-based crates on MSVC's `cl.exe` + `ml64.exe`
# (`tract-linalg` 0.23.11's x86_64 VNNI probe emits MASM syntax and fails under `CC=clang-cl`).
find_program(_kalamu_clang_cl NAMES clang-cl HINTS "C:/Program Files/LLVM/bin")
if(_kalamu_clang_cl)
  set(CMAKE_C_COMPILER "${_kalamu_clang_cl}")
  set(CMAKE_CXX_COMPILER "${_kalamu_clang_cl}")
endif()
