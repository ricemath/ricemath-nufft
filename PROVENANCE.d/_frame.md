# Provenance

The code is written new from the mathematics. No upstream code is ported.

## Methods

Barnett, Magland and af Klinteberg 2019 (the exponential-of-semicircle kernel), Dutt and Rokhlin 1993, Greengard and Lee 2004, as recalled (`read: none`). FINUFFT (Apache-2.0): documentation only.

`read: none` means that no text of the source was read for the seed.

## Not permitted

NFFT3, ducc0, FFTW and every other GPL or LGPL code: do not read, run or copy it.

## Tools

| Tool | Licence | Use |
|---|---|---|
| Python standard library | PSF-2.0 | the fixture generator and the gate checks |
| mpmath | BSD-3-Clause | called by the fixture generator |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-23 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public documentation | Used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
<!-- parts -->
