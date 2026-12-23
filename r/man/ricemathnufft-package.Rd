\name{ricemathnufft-package}
\alias{ricemathnufft-package}
\alias{ricemathnufft}
\alias{nufft1}
\alias{nufft2}
\alias{nufft3}
\alias{polar}
\title{Non-uniform fast Fourier transforms with uncertainties}
\description{
Fast Fourier transforms of types 1, 2 and 3 for points that are not evenly spaced.
Give \code{std_dev} or \code{point_std_dev} to get the variance of each result.
See the file README.md of the package for every function.
}
\usage{
nufft1(points, strengths, modes, sign = -1, eps = 1e-6, std_dev = NULL,
       point_std_dev = NULL, precision = 64L)
}
\arguments{
\item{points}{Angles in radians.}
\item{strengths}{One complex value for each point.}
\item{modes}{Number of output modes.}
\item{sign}{-1 or 1.}
\item{eps}{Accuracy.}
\item{std_dev}{Optional uncertainty of the values.}
\item{point_std_dev}{Optional uncertainty of the points.}
\item{precision}{64 or 32.}
}
\value{A complex vector, or a list with \code{values} and \code{variance}.}
