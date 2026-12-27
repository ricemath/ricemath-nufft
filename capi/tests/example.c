#include <stdio.h>

#include "ricemath_nufft.h"

#include "f32_calls.inc"

int main(void)
{
    const double points[2] = {0.0, 1.5707963267948966};
    const rm_nufft_complex strengths[2] = {{1.0, 0.0}, {0.0, 1.0}};
    rm_nufft_complex out[3];
    rm_nufft_error error;
    size_t k;
    int32_t status = rm_nufft_nudft1_direct(points, 2, strengths, 2, RM_NUFFT_SIGN_PLUS, out, 3,
                                            &error);
    if (status != RM_NUFFT_OK) {
        (void)printf("error %d: %s: %s\n", (int)status, error.name, error.reason);
        return 1;
    }
    for (k = 0; k < 3; k++) {
        (void)printf("mode %d: %.6f %.6f\n", (int)k - 1, out[k].re, out[k].im);
    }
    if (f32_replay() != 0) {
        (void)printf("f32 replay failed\n");
        return 1;
    }
    return 0;
}
