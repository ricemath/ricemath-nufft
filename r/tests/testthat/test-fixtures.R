# Replays the rows of tests/fixtures/values.tsv (made by tools/oracle/gen_fixtures.py).
fixture_path <- function() {
  env <- Sys.getenv("RM_NUFFT_FIXTURES")
  if (nzchar(env)) return(env)
  file.path("..", "..", "..", "tests", "fixtures", "values.tsv")
}

rows <- function(name) {
  lines <- readLines(fixture_path())
  lines <- lines[!startsWith(lines, "#")][-1]
  parts <- strsplit(lines, "\t", fixed = TRUE)
  parts <- Filter(function(p) p[1] == name, parts)
  lapply(parts, function(p) list(args = strsplit(p[2], ";", fixed = TRUE)[[1]], value = p[4],
                                 scale = as.numeric(p[5])))
}
nums <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
cplx <- function(text) { v <- nums(text); complex(real = v[c(TRUE, FALSE)], imaginary = v[c(FALSE, TRUE)]) }
flat <- function(z) as.vector(rbind(Re(z), Im(z)))
sgn <- function(a) if (a == "1") 1 else -1

check_close <- function(got, row, eps) {
  expected <- nums(row$value)
  expect_equal(length(got), length(expected))
  expect_lte(max(abs(got - expected)), 10 * eps * row$scale)
}

for (prec in c(64L, 32L)) {
  eps <- if (prec == 64L) 1e-6 else 1e-3
  label <- paste0("(f", prec, ")")

  test_that(paste("1D types 1 and 2 replay the fixtures", label), {
    for (r in rows("type1_1d")) {
      out <- nufft1(nums(r$args[3]), cplx(r$args[4]), as.integer(r$args[2]), sign = sgn(r$args[1]),
                    eps = eps, precision = prec)
      check_close(flat(out), r, eps)
    }
    for (r in rows("type2_1d")) {
      out <- nufft2(nums(r$args[3]), cplx(r$args[4]), sign = sgn(r$args[1]), eps = eps,
                    precision = prec)
      check_close(flat(out), r, eps)
    }
  })

  test_that(paste("2D and 3D types 1 and 2 replay the fixtures", label), {
    for (d in 2:3) {
      f1 <- get(paste0("nufft1_", d, "d"))
      f2 <- get(paste0("nufft2_", d, "d"))
      for (r in rows(paste0("type1_", d, "d"))) {
        pts <- matrix(nums(r$args[3]), ncol = d, byrow = TRUE)
        out <- f1(pts, cplx(r$args[4]), nums(r$args[2]), sign = sgn(r$args[1]), eps = eps,
                  precision = prec)
        check_close(flat(out), r, eps)
      }
      for (r in rows(paste0("type2_", d, "d"))) {
        pts <- matrix(nums(r$args[3]), ncol = d, byrow = TRUE)
        out <- f2(pts, cplx(r$args[4]), nums(r$args[2]), sign = sgn(r$args[1]), eps = eps,
                  precision = prec)
        check_close(flat(out), r, eps)
      }
    }
  })

  test_that(paste("type 3 replays the fixtures", label), {
    for (d in 1:3) {
      for (r in rows(paste0("type3_", d, "d"))) {
        tg <- matrix(nums(r$args[2]), ncol = d, byrow = TRUE)
        pts <- matrix(nums(r$args[3]), ncol = d, byrow = TRUE)
        out <- nufft3(pts, complex(real = nums(r$args[4])[c(TRUE, FALSE)],
                                   imaginary = nums(r$args[4])[c(FALSE, TRUE)]), tg,
                      sign = sgn(r$args[1]), eps = eps, precision = prec)
        check_close(flat(out), r, eps)
      }
    }
  })
}

test_that("the direct sums agree with the fixtures", {
  for (r in rows("type1_1d")) {
    out <- nudft1_direct(nums(r$args[3]), cplx(r$args[4]), as.integer(r$args[2]), sign = sgn(r$args[1]))
    check_close(flat(out), r, 1e-9)
  }
  for (r in rows("type2_1d")) {
    out <- nudft2_direct(nums(r$args[3]), cplx(r$args[4]), sign = sgn(r$args[1]))
    check_close(flat(out), r, 1e-9)
  }
})

test_that("polar replays the fixtures", {
  for (r in rows("polar")) {
    a <- as.numeric(r$args)
    got <- unname(polar(complex(real = a[1], imaginary = a[2]), a[3:5]))
    expected <- nums(r$value)
    expect_lte(max(abs(got - expected) / (1 + abs(expected))), 1e-14)
  }
})

test_that("type 1 with uncertainty replays the fixture values", {
  for (r in rows("type1_1d_u")) {
    n <- as.integer(r$args[1])
    res <- nufft1(nums(r$args[2]), cplx(r$args[3]), n, eps = 1e-6, std_dev = cplx(r$args[4]),
                  point_std_dev = nums(r$args[5]))
    expect_equal(length(res$values), n)
    expect_equal(dim(res$variance), c(n, 3L))
    expected <- nums(r$value)
    got <- c(flat(res$values), as.vector(t(res$variance)))
    expect_equal(length(got), length(expected))
    expect_lte(max(abs(got - expected)), 10 * 1e-6 * r$scale)
  }
})
