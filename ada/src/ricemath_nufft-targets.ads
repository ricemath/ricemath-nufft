--  Fourier sums at arbitrary target frequencies (src/targets.rs). A point
--  or a target is one row of a matrix with one column for each axis (1, 2
--  or 3 axes); Rust has an array type with a fixed axis count.

with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Grid;
with Ricemath_Nufft.Line;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;

generic
   type Real is digits <>;
   with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   with package Ty is new Ricemath_Nufft.Types (Real);
   with package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
   with package Ln is new Ricemath_Nufft.Line (Real, Ops, Ty, Nd);
   with package Gr is new Ricemath_Nufft.Grid (Real, Ops, Ty, Nd);
package Ricemath_Nufft.Targets with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   function Nufft3_Scratch_Len
     (Points, Targets : Gr.Point_Array; Eps : Real) return Ln.Length_Result;
   --  The number of complex scratch items for a type 3 sum: the modes of the
   --  small grid, the cells of the Fourier grid and the longest axis.
   --  Units: Eps is a relative tolerance without unit; the size is a count
   --  of complex items.
   --  Errors, in this order: Invalid_Input "points" for a column count other
   --  than 1, 2 or 3; Length "targets" when the column counts differ; the
   --  errors of Line.Nufft_Scratch_Len for Eps; Invalid_Input "points" or
   --  "targets" for a value that is not finite; Invalid_Input "targets" for
   --  a range or phase that is too large, for more than 2**32 - 1 cells or
   --  for a scratch size that does not fit; Overflow "nufft3_scratch_len"
   --  when a size does not fit in a Natural (Rust allows more).

   function Nufft3
     (Points    : Gr.Point_Array;
      Strengths : Nd.Complex_Array;
      Targets   : Gr.Point_Array;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  The type 3 sum (points to targets), fast:
   --  Output (k) = sum over j of Strengths (j) * e^(+-i Targets (k) . Points
   --  (j)), with a Gaussian spread, a Fourier sum on a grid and an
   --  interpolation; sums with at most 4096 terms use the defining sum.
   --  Units: points and targets are in radians and in 1 / radians.
   --  Errors, in this order: Length "strengths"; Length "out"; Invalid_Input
   --  "strengths" for a value that is not finite; those of
   --  Nufft3_Scratch_Len; Length "scratch". Output is then unchanged.

   function Nufft3_U
     (Points    : Gr.Point_Array;
      Strengths : Nd.Complex_Array;
      Targets   : Gr.Point_Array;
      Std_Dev   : Gr.Grid_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  Nufft3 plus the variance of each target. Output has the same bits as
   --  Nufft3. The strength part uses the squared uncertainties (a sum with
   --  the doubled targets); the position part is the first derivative.
   --  Units: the variances have the square of the unit of the strengths.
   --  Errors, in this order: those of Nufft3; Length "std_dev" (not one and
   --  not the count of points) or Invalid_Input "std_dev" (negative, not
   --  finite); Length "variance". Output and Variance are then unchanged.

end Ricemath_Nufft.Targets;
