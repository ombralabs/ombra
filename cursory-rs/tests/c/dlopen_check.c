/* Loads the built library the way a browser does (run time, by path) and calls it through
 * include/cursory.h. Usage: dlopen_check <path to libcursory.{dylib,so}> */
#include <dlfcn.h>
#include <stdio.h>
#include "cursory.h"

int main(int argc, char** argv) {
  void* lib = dlopen(argv[1], RTLD_NOW | RTLD_LOCAL);
  if (!lib) { fprintf(stderr, "dlopen: %s\n", dlerror()); return 1; }
  uint32_t (*abi)(void) = (uint32_t (*)(void))dlsym(lib, "cursory_abi_version");
  const char* (*version)(void) = (const char* (*)(void))dlsym(lib, "cursory_version");
  size_t (*count)(void) = (size_t (*)(void))dlsym(lib, "cursory_record_count");
  int32_t (*generate)(cursory_point, cursory_point, const cursory_options*, cursory_trajectory*) =
      (int32_t (*)(cursory_point, cursory_point, const cursory_options*, cursory_trajectory*))dlsym(lib, "cursory_generate");
  void (*release)(cursory_trajectory*) = (void (*)(cursory_trajectory*))dlsym(lib, "cursory_trajectory_free");
  if (!abi || !version || !count || !generate || !release || abi() != CURSORY_ABI_VERSION) { fprintf(stderr, "symbols or ABI\n"); return 1; }
  cursory_options o = {60.0, 1.0, 7, 0.65, NULL, 0};
  cursory_trajectory t;
  cursory_point a = {100, 200}, b = {900, 500};
  if (generate(a, b, &o, &t) != CURSORY_OK) { fprintf(stderr, "generate\n"); return 1; }
  printf("%s, %zu records, %zu points, %lld ms, end (%g, %g)\n", version(), count(), t.len,
         (long long)t.timings_ms[t.len - 1], t.points[t.len - 1].x, t.points[t.len - 1].y);
  int ok = t.points[t.len - 1].x == 900 && t.points[t.len - 1].y == 500 && t.timings_ms[0] == 0;
  release(&t);
  return ok ? 0 : 1;
}
