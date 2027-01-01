/* cursory-rs C ABI. LGPL-3.0-or-later. Load at run time (dlopen/LoadLibrary) and check
 * cursory_abi_version() == CURSORY_ABI_VERSION before calling anything else.
 *
 * All functions are thread-safe: the recorded dataset is parsed once, on first use, and
 * generation keeps no state between calls. Concurrent calls must not share one `out`.
 * No panic crosses the boundary; an internal failure comes back as CURSORY_ERR_INTERNAL. */
#ifndef CURSORY_H_
#define CURSORY_H_

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define CURSORY_ABI_VERSION 1u

#define CURSORY_OK 0
#define CURSORY_ERR_NULL (-1)     /* options or out is NULL */
#define CURSORY_ERR_INVALID (-2)  /* non-finite input, an option out of its range, bad selection bias */
#define CURSORY_ERR_INTERNAL (-3) /* the bundled dataset failed to parse, or a panic was contained */

typedef struct { double x, y; } cursory_point;

typedef struct {
  double frequency_hz;            /* samples per second: > 0 and <= 10000, fractional allowed */
  double frequency_randomizer_ms; /* jitter added to each sample interval, ms: 0 to 1000 */
  uint64_t seed;
  double directness;              /* 0..1 */
  const double* selection_bias;   /* NULL = the original selection (selection_bias_len is then ignored);
                                     otherwise one finite entry >= 0 per recording */
  size_t selection_bias_len;      /* must equal cursory_record_count() when selection_bias is set,
                                     else CURSORY_ERR_INVALID (nothing is read) */
} cursory_options;

typedef struct {
  cursory_point* points;
  int64_t* timings_ms; /* from the first point */
  size_t len;
} cursory_trajectory;

uint32_t cursory_abi_version(void);
const char* cursory_version(void);

/* Number of recordings; parses the bundled dataset on the first call.
 * Returns 0 if the dataset fails to parse. */
size_t cursory_record_count(void);

/* Generates a trajectory from start to end. Unless out is NULL, *out is zeroed first and filled only
 * on CURSORY_OK, so it is safe to pass to cursory_trajectory_free() on every path. Every CURSORY_OK
 * needs one cursory_trajectory_free(). Option ranges are those documented at cursory_options;
 * anything outside them is CURSORY_ERR_INVALID. */
int32_t cursory_generate(cursory_point start, cursory_point end,
                         const cursory_options* options, cursory_trajectory* out);

/* Releases what cursory_generate() put in *trajectory and zeroes it. NULL, and a trajectory that is
 * already zeroed (a failed cursory_generate(), or one freed before), are no-ops. */
void cursory_trajectory_free(cursory_trajectory* trajectory);

#ifdef __cplusplus
}
#endif

#endif /* CURSORY_H_ */
