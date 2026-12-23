# R interface to the C library of ricemath-nufft. Points are in radians.

.kinds <- c("ok", "invalid_input", "length", "overflow", "null_pointer", "internal")

.fail <- function(kind, name, reason, expected = 0, found = 0) {
  stop(structure(
    class = c("ricemath_nufft_error", "error", "condition"),
    list(message = paste0(name, ": ", reason), call = NULL, kind = kind, name = name,
         reason = reason, expected = expected, found = found)
  ))
}

.check <- function(res) {
  if (res$status != 0L) {
    .fail(.kinds[res$status + 1L], res$name, res$reason, res$numbers[1], res$numbers[2])
  }
  res
}

.prec <- function(precision) {
  if (!(is.numeric(precision) && length(precision) == 1L && precision %in% c(32, 64))) {
    .fail("invalid_input", "precision", "must be 32 or 64")
  }
  as.integer(precision)
}

.sign <- function(sign) {
  if (!(is.numeric(sign) && length(sign) == 1L && sign %in% c(-1, 1))) {
    .fail("invalid_input", "sign", "must be -1 or 1")
  }
  if (sign == 1) 1L else 0L
}

.eps <- function(eps) {
  if (!(is.numeric(eps) && length(eps) == 1L)) .fail("invalid_input", "eps", "must be a real number")
  as.double(eps)
}

.size <- function(x, name) {
  if (!(is.numeric(x) && length(x) == 1L && !is.na(x) && x == floor(x))) {
    .fail("invalid_input", name, "must be a whole number")
  }
  if (x < 0) .fail("invalid_input", name, "must not be negative")
  if (x >= 2^40) .fail("overflow", name, "size overflow")
  as.double(x)
}

.reals <- function(x, name) {
  if (!is.numeric(x) && !is.logical(x)) .fail("invalid_input", name, "must be real numbers")
  as.double(x)
}

.cplx <- function(x, name) {
  if (!is.numeric(x) && !is.complex(x) && !is.logical(x)) {
    .fail("invalid_input", name, "must be numbers")
  }
  as.complex(x)
}

# Flatten coordinates, one row for each point, the last axis fastest.
.rows <- function(x, dim, name) {
  if (is.matrix(x)) {
    if (ncol(x) != dim) .fail("invalid_input", name, "column count must fit the dimension")
    return(.reals(as.vector(t(x)), name))
  }
  v <- .reals(x, name)
  if (length(v) %% dim != 0L) {
    .fail("invalid_input", name, "coordinate count must fit the dimension")
  }
  v
}

.std <- function(std_dev, point_std_dev, dim) {
  if (is.null(std_dev) && is.null(point_std_dev)) return(NULL)
  s <- if (is.null(std_dev)) {
    complex(real = 0, imaginary = 0)
  } else if (is.complex(std_dev)) {
    std_dev
  } else {
    v <- .reals(std_dev, "std_dev")
    complex(real = v, imaginary = v)
  }
  p <- if (is.null(point_std_dev)) {
    rep(0, dim)
  } else if (length(point_std_dev) == 1L) {
    rep(.reals(point_std_dev, "point_std_dev"), dim)
  } else {
    .rows(point_std_dev, dim, "point_std_dev")
  }
  list(sd = s, psd = p)
}

.scratch <- function(prec, kind, dim, eps, n = 0, shape = NULL, points = NULL, targets = NULL) {
  r <- .check(.Call(C_rm_scratch, prec, kind, dim, eps, as.double(n), as.double(shape),
                    as.double(points), as.double(targets)))
  r$out
}

.line_scratch <- function(prec, modes, eps, unc) {
  .scratch(prec, 1L, 1L, eps, if (unc) 2 * modes + 1 else modes)
}

.run <- function(prec, kind, dim, points, vals, std, aux, sign, eps, outn, varn = outn,
                 scn = 0, count = 1, mo = 0L) {
  unc <- !is.null(std)
  r <- .check(.Call(
    C_rm_run, prec, as.integer(kind), as.integer(dim), as.integer(unc), points, vals,
    if (unc) std$sd else complex(0), if (unc) std$psd else double(0),
    aux, sign, eps, as.double(count), as.integer(mo), as.double(outn),
    as.double(if (unc) varn else 0), as.double(scn)
  ))
  if (!unc) return(r$out)
  colnames(r$variance) <- c("re", "im", "covariance")
  list(values = r$out, variance = r$variance)
}

# Type 1 sum, direct. Result has `modes` values, mode k from -modes %/% 2.
nudft1_direct <- function(points, strengths, modes, sign = -1, std_dev = NULL,
                          point_std_dev = NULL, precision = 64L) {
  pr <- .prec(precision)
  m <- .size(modes, "size")
  .run(pr, 1L, 1L, .reals(points, "points"), .cplx(strengths, "strengths"),
       .std(std_dev, point_std_dev, 1L), NULL, .sign(sign), 0, m)
}

# Type 2 sum, direct. It has no uncertainty form.
nudft2_direct <- function(points, modes, sign = -1, precision = 64L) {
  pr <- .prec(precision)
  p <- .reals(points, "points")
  .run(pr, 2L, 1L, p, .cplx(modes, "modes"), NULL, NULL, .sign(sign), 0, length(p))
}

nufft1 <- function(points, strengths, modes, sign = -1, eps = 1e-6, std_dev = NULL,
                   point_std_dev = NULL, precision = 64L) {
  pr <- .prec(precision)
  m <- .size(modes, "size")
  e <- .eps(eps)
  s <- .std(std_dev, point_std_dev, 1L)
  .run(pr, 3L, 1L, .reals(points, "points"), .cplx(strengths, "strengths"), s, NULL,
       .sign(sign), e, m, scn = .line_scratch(pr, m, e, !is.null(s)))
}

nufft2 <- function(points, modes, sign = -1, eps = 1e-6, std_dev = NULL, point_std_dev = NULL,
                   precision = 64L) {
  pr <- .prec(precision)
  e <- .eps(eps)
  p <- .reals(points, "points")
  c <- .cplx(modes, "modes")
  s <- .std(std_dev, point_std_dev, 1L)
  .run(pr, 4L, 1L, p, c, s, NULL, .sign(sign), e, length(p),
       scn = .line_scratch(pr, length(c), e, !is.null(s)))
}

nufft_scratch_len <- function(n, eps = 1e-6, precision = 64L) {
  .scratch(.prec(precision), 1L, 1L, .eps(eps), .size(n, "n"))
}

.shape <- function(shape, dim) {
  if (length(shape) != dim) .fail("invalid_input", "shape", "axis count must fit the dimension")
  vapply(shape, .size, 0, name = "shape")
}

nufft_grid_scratch_len <- function(shape, eps = 1e-6, precision = 64L) {
  d <- length(shape)
  if (!(d %in% c(2L, 3L))) .fail("invalid_input", "shape", "axis count must fit the dimension")
  .scratch(.prec(precision), 2L, d, .eps(eps), shape = .shape(shape, d))
}

.grid <- function(kind, dim, points, vals, shape, sign, eps, std_dev, point_std_dev, precision) {
  pr <- .prec(precision)
  sh <- .shape(shape, dim)
  p <- .rows(points, dim, "points")
  c <- .cplx(vals, if (kind == 5L) "strengths" else "modes")
  e <- .eps(eps)
  s <- .std(std_dev, point_std_dev, dim)
  outn <- if (kind == 5L) prod(sh) else length(p) / dim
  if (outn >= 2^40) .fail("overflow", "shape", "size overflow")
  .run(pr, kind, dim, p, c, s, sh, .sign(sign), e, outn,
       scn = .scratch(pr, 2L, dim, e, shape = sh))
}

nufft1_2d <- function(points, strengths, shape, sign = -1, eps = 1e-6, std_dev = NULL,
                      point_std_dev = NULL, precision = 64L) {
  .grid(5L, 2L, points, strengths, shape, sign, eps, std_dev, point_std_dev, precision)
}
nufft2_2d <- function(points, modes, shape, sign = -1, eps = 1e-6, std_dev = NULL,
                      point_std_dev = NULL, precision = 64L) {
  .grid(6L, 2L, points, modes, shape, sign, eps, std_dev, point_std_dev, precision)
}
nufft1_3d <- function(points, strengths, shape, sign = -1, eps = 1e-6, std_dev = NULL,
                      point_std_dev = NULL, precision = 64L) {
  .grid(5L, 3L, points, strengths, shape, sign, eps, std_dev, point_std_dev, precision)
}
nufft2_3d <- function(points, modes, shape, sign = -1, eps = 1e-6, std_dev = NULL,
                      point_std_dev = NULL, precision = 64L) {
  .grid(6L, 3L, points, modes, shape, sign, eps, std_dev, point_std_dev, precision)
}

.dim <- function(dimension, points) {
  d <- if (is.null(dimension)) (if (is.matrix(points)) ncol(points) else 1L) else dimension
  if (!(is.numeric(d) && length(d) == 1L && d %in% 1:3)) {
    .fail("invalid_input", "dimension", "must be 1, 2 or 3")
  }
  as.integer(d)
}

nufft3_scratch_len <- function(points, targets, eps = 1e-6, dimension = NULL, precision = 64L) {
  d <- .dim(dimension, points)
  .scratch(.prec(precision), 3L, d, .eps(eps), points = .rows(points, d, "points"),
           targets = .rows(targets, d, "targets"))
}

nufft3 <- function(points, strengths, targets, sign = -1, eps = 1e-6, dimension = NULL,
                   std_dev = NULL, point_std_dev = NULL, precision = 64L) {
  pr <- .prec(precision)
  d <- .dim(dimension, points)
  p <- .rows(points, d, "points")
  t <- .rows(targets, d, "targets")
  e <- .eps(eps)
  s <- .std(std_dev, point_std_dev, d)
  .run(pr, 7L, d, p, .cplx(strengths, "strengths"), s, t, .sign(sign), e, length(t) / d,
       scn = .scratch(pr, 3L, d, e, points = p, targets = t))
}

.order <- function(mode_order) {
  if (!(is.character(mode_order) && length(mode_order) == 1L && mode_order %in% c("rising", "fft"))) {
    .fail("invalid_input", "mode_order", "must be rising or fft")
  }
  if (mode_order == "rising") 0L else 1L
}

.batch <- function(kind, points, vals, modes, count, sign, eps, mode_order, std_dev,
                   point_std_dev, precision) {
  pr <- .prec(precision)
  p <- .reals(points, "points")
  c <- .cplx(vals, if (kind == 8L) "strengths" else "modes")
  k <- .size(count, "count")
  if (k == 0) .fail("invalid_input", "count", "must not be zero")
  m <- if (is.null(modes)) length(c) / k else .size(modes, "size")
  if (m != floor(m)) .fail("length", "modes", "length does not fit count")
  e <- .eps(eps)
  s <- .std(std_dev, point_std_dev, 1L)
  n <- if (kind == 8L) m else length(p)
  .run(pr, kind, 1L, p, c, s, NULL, .sign(sign), e, n * k, varn = n,
       scn = .line_scratch(pr, m, e, !is.null(s)), count = k, mo = .order(mode_order))
}

nufft1_batch <- function(points, strengths, modes, count = 1, sign = -1, eps = 1e-6,
                         mode_order = "rising", std_dev = NULL, point_std_dev = NULL,
                         precision = 64L) {
  .batch(8L, points, strengths, modes, count, sign, eps, mode_order, std_dev, point_std_dev,
         precision)
}

nufft2_batch <- function(points, modes, count = 1, sign = -1, eps = 1e-6,
                         mode_order = "rising", std_dev = NULL, point_std_dev = NULL,
                         precision = 64L) {
  .batch(9L, points, modes, NULL, count, sign, eps, mode_order, std_dev, point_std_dev, precision)
}

polar <- function(value, variance, precision = 64L) {
  pr <- .prec(precision)
  if (!(length(value) == 1L && (is.numeric(value) || is.complex(value)))) {
    .fail("invalid_input", "value", "must be one number")
  }
  if (!(is.numeric(variance) && length(variance) == 3L)) {
    .fail("invalid_input", "variance", "must be c(var_re, var_im, covariance)")
  }
  v <- as.complex(value)
  r <- .check(.Call(C_rm_polar, pr, Re(v), Im(v), variance[1], variance[2], variance[3]))
  stats::setNames(r$out, c("amplitude", "amplitude_std_dev", "phase", "phase_std_dev"))
}
