pts <- c(-2.5, -1.0, 0.3, 1.1, 2.9)
str <- complex(real = c(1, -2, 0.5, 3, -1), imaginary = c(0, 1, -1, 0.5, 2))

test_that("the _u forms keep the values of the plain forms and have a zero variance for zero input", {
  a <- nufft1(pts, str, 8)
  b <- nufft1(pts, str, 8, std_dev = 0)
  expect_identical(a, b$values)
  expect_true(all(b$variance == 0))
  expect_equal(dim(b$variance), c(8L, 3L))
  d <- nudft1_direct(pts, str, 8, std_dev = 0.1)
  expect_true(all(d$variance[, 1:2] > 0))
  m <- nufft2(pts, str)
  expect_identical(m, nufft2(pts, str, std_dev = 0)$values)
  expect_true(all(nufft2(pts, str, std_dev = 0.1)$variance[, 1] > 0))
})

test_that("the 2D and 3D forms with uncertainty keep their values", {
  p2 <- cbind(pts, rev(pts) / 2)
  p3 <- cbind(p2, pts / 3)
  m2 <- complex(real = seq_len(12), imaginary = 0)
  expect_identical(nufft1_2d(p2, str, c(3, 4)), nufft1_2d(p2, str, c(3, 4), std_dev = 0)$values)
  expect_identical(nufft2_2d(p2, m2, c(3, 4)), nufft2_2d(p2, m2, c(3, 4), point_std_dev = 0)$values)
  expect_identical(nufft1_3d(p3, str, c(2, 3, 2)), nufft1_3d(p3, str, c(2, 3, 2), std_dev = 0)$values)
  expect_identical(nufft2_3d(p3, m2, c(2, 3, 2)), nufft2_3d(p3, m2, c(2, 3, 2), std_dev = 0)$values)
  expect_gt(nufft_grid_scratch_len(c(3, 4)), 0)
  expect_gt(nufft_grid_scratch_len(c(2, 3, 2)), 0)
  expect_gt(nufft3_scratch_len(p2, p2), 0)
})

test_that("type 3 with uncertainty keeps its values", {
  tg <- c(0, 1.5, -2)
  expect_identical(nufft3(pts, str, tg), nufft3(pts, str, tg, std_dev = 0)$values)
  p2 <- cbind(pts, pts / 2)
  t2 <- cbind(tg, tg)
  expect_identical(nufft3(p2, str, t2), nufft3(p2, str, t2, std_dev = 0)$values)
  p3 <- cbind(p2, pts / 3)
  t3 <- cbind(t2, tg)
  expect_identical(nufft3(p3, str, t3), nufft3(p3, str, t3, std_dev = 0)$values)
})

test_that("a batch equals one transform for each vector", {
  two <- c(str, rev(str))
  b <- nufft1_batch(pts, two, 8, count = 2)
  expect_equal(b[1:8], nufft1(pts, str, 8))
  expect_equal(b[9:16], nufft1(pts, rev(str), 8))
  bf <- nufft1_batch(pts, str, 8, mode_order = "fft")
  expect_equal(length(bf), 8L)
  modes <- complex(real = rep(1, 12), imaginary = 0)
  b2 <- nufft2_batch(pts, modes, count = 2)
  expect_equal(b2[1:5], nufft2(pts, modes[1:6]))
  u <- nufft1_batch(pts, two, 8, count = 2, std_dev = 0.1)
  expect_equal(length(u$values), 16L)
  expect_equal(nrow(u$variance), 8L)
  u2 <- nufft2_batch(pts, modes, count = 2, std_dev = 0.1)
  expect_equal(nrow(u2$variance), 5L)
})

test_that("scratch length is positive", {
  expect_gt(nufft_scratch_len(16, 1e-6), 0)
})

test_that("single precision is close to double precision", {
  expect_equal(nufft1(pts, str, 8, eps = 1e-3, precision = 32L), nufft1(pts, str, 8), tolerance = 1e-3)
  expect_equal(nudft1_direct(pts, str, 8, precision = 32L), nudft1_direct(pts, str, 8), tolerance = 1e-4)
  expect_equal(nudft2_direct(pts, str, precision = 32L), nudft2_direct(pts, str), tolerance = 1e-4)
  u <- nufft1(pts, str, 8, eps = 1e-3, std_dev = 0.1, precision = 32L)
  expect_equal(dim(u$variance), c(8L, 3L))
  expect_equal(unname(polar(3 + 4i, c(0.25, 0.25, 0), precision = 32L))[1], 5, tolerance = 1e-5)
})

test_that("the direct sum of a point at zero is the strength", {
  expect_equal(nudft1_direct(0, 1, 3), complex(real = c(1, 1, 1), imaginary = 0))
})

test_that("type 3 selects each dimension and precision with uncertainty", {
  # Given coordinates in each dimension, when precision or uncertainty is selected,
  # then matrix and explicit-dimension calls agree and zero uncertainty keeps values.
  for (prec in c(64L, 32L)) {
    eps <- if (prec == 64L) 1e-9 else 1e-3
    for (d in 1:3) {
      p <- outer(pts, seq_len(d), "/")
      t <- outer(c(-1, 0, 1), seq_len(d), "/")
      for (sg in c(-1, 1)) {
        plain <- nufft3(p, str, t, sign = sg, eps = eps, precision = prec)
        explicit <- nufft3(as.vector(t(p)), str, as.vector(t(t)), sign = sg,
                           eps = eps, dimension = d, precision = prec)
        expect_identical(plain, explicit)
        for (std in list(list(std_dev = 0), list(point_std_dev = 0))) {
          measured <- do.call(nufft3, c(list(points = p, strengths = str, targets = t,
                                           sign = sg, eps = eps, precision = prec), std))
          expect_identical(plain, measured$values)
          expect_identical(dim(measured$variance), c(3L, 3L))
          expect_true(all(measured$variance == 0))
        }
      }
      expect_identical(nufft3_scratch_len(p, t, eps = eps, precision = prec),
                       nufft3_scratch_len(as.vector(t(p)), as.vector(t(t)), eps = eps,
                                          dimension = d, precision = prec))
      bad <- tryCatch(nufft3(p, str, t, eps = eps, precision = prec, std_dev = -1),
                      ricemath_nufft_error = function(e) e)
      expect_s3_class(bad, "ricemath_nufft_error")
      expect_identical(bad$kind, "invalid_input")
    }
    for (shape in list(c(3, 4), c(2, 3, 2))) {
      expect_gt(nufft_grid_scratch_len(shape, eps = eps, precision = prec), 0)
      bad <- tryCatch(nufft_grid_scratch_len(shape, eps = -1, precision = prec),
                      ricemath_nufft_error = function(e) e)
      expect_s3_class(bad, "ricemath_nufft_error")
      expect_identical(bad$kind, "invalid_input")
    }
  }
})
