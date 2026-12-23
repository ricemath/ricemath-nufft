expect_nufft_error <- function(expr, kind) {
  err <- tryCatch(expr, ricemath_nufft_error = function(e) e)
  expect_s3_class(err, "ricemath_nufft_error")
  if (!missing(kind)) expect_equal(err$kind, kind)
  err
}

test_that("input that the C library rejects gives an R error and the session goes on", {
  e <- expect_nufft_error(nufft1(c(0, 1), 1, 4), "length")
  expect_equal(e$name, "strengths")
  expect_nufft_error(nufft1(0, 1, 4, eps = -1), "invalid_input")
  expect_nufft_error(nufft1(NaN, 1, 4), "invalid_input")
  expect_nufft_error(nufft1(0, complex(real = Inf, imaginary = 0), 4), "invalid_input")
  expect_nufft_error(nufft1(0, 1, 4, std_dev = -1), "invalid_input")
  expect_nufft_error(nudft1_direct(c(0, 1), 1, 3), "length")
  expect_nufft_error(nudft1_direct(0, 1, 0), "length")
  expect_nufft_error(nufft2_2d(cbind(0, 0), rep(1, 5), c(2, 3)), "length")
  expect_nufft_error(nufft3(0, c(1, 2), 0), "length")
  expect_nufft_error(nufft1_batch(0, c(1, 2, 3), 2, count = 2), "length")
  expect_true(TRUE)
})

test_that("input that R checks first gives the same kind of error", {
  expect_nufft_error(nufft1(0, 1, 4, sign = 2), "invalid_input")
  expect_nufft_error(nufft1(0, 1, -1), "invalid_input")
  expect_nufft_error(nufft1(0, 1, 4, precision = 16L), "invalid_input")
  expect_nufft_error(nufft1("a", 1, 4), "invalid_input")
  expect_nufft_error(nufft1_2d(cbind(0, 0), 1, c(2, 2, 2)), "invalid_input")
  expect_nufft_error(nufft1_batch(0, 1, 1, mode_order = "up"), "invalid_input")
  expect_nufft_error(nufft1_batch(0, 1, 1, count = 0), "invalid_input")
  expect_nufft_error(nufft3(0, 1, 0, dimension = 4), "invalid_input")
  expect_nufft_error(nufft_scratch_len(2^50), "overflow")
})

test_that("polar fails for a value that is zero within its uncertainty", {
  expect_nufft_error(polar(0.5 + 0.5i, c(1, 1, 0)))
  expect_nufft_error(polar(0 + 0i, c(0, 0, 0)))
  expect_nufft_error(polar(5 + 0i, c(-1, 1, 0)), "invalid_input")
})

test_that("the error message names the argument and the reason", {
  e <- expect_nufft_error(nufft1(0, 1, 4, eps = -1))
  expect_match(conditionMessage(e), "eps")
})
