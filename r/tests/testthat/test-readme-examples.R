# Runs the R examples of r/README.md in order, in one new environment.
# Installation commands are bash blocks, so they are not run here.
# Blocks that only show a call are not ```r blocks, so they are not run here either.

readme_path <- function() {
  candidates <- c(
    testthat::test_path("..", "..", "README.md"),
    file.path("r", "README.md")
  )
  found <- candidates[file.exists(candidates)]
  if (length(found) == 0) NA_character_ else found[[1]]
}

readme_r_blocks <- function(lines) {
  starts <- which(lines == "```r")
  blocks <- list()
  for (start in starts) {
    end <- start + which(lines[(start + 1):length(lines)] == "```")[1]
    blocks[[length(blocks) + 1]] <- lines[(start + 1):(end - 1)]
  }
  blocks
}

test_that("r/README.md is present", {
  expect_false(is.na(readme_path()))
})

test_that("the examples of r/README.md run in order", {
  path <- readme_path()
  if (is.na(path)) fail("r/README.md is missing")
  blocks <- readme_r_blocks(readLines(path, encoding = "UTF-8"))
  expect_gt(length(blocks), 0)
  env <- new.env(parent = globalenv())
  for (i in seq_along(blocks)) {
    code <- paste(blocks[[i]], collapse = "\n")
    result <- tryCatch(
      {
        eval(parse(text = code, keep.source = FALSE), envir = env)
        NULL
      },
      error = function(e) conditionMessage(e)
    )
    expect_null(result, label = paste("example", i, "of r/README.md"))
  }
})
