--  The fast sums on two- and three-dimensional tensor grids (src/grid.rs).
--  The last axis varies fastest.

with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;

generic
   type Real is digits <>;
   with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   with package Ty is new Ricemath_Nufft.Types (Real);
   with package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
package Ricemath_Nufft.Grid with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   type Shape_Array is array (Positive range <>) of Natural;
   subtype Shape_2 is Shape_Array (1 .. 2);
   subtype Shape_3 is Shape_Array (1 .. 3);
   --  The size of each axis. Each axis rises from -Shape (axis) / 2.

   type Point_Array is
     array (Positive range <>, Positive range <>) of Real;
   --  One row for each point and one column for each axis, in radians.
   --  Rust has an array type with a fixed axis count; here a function that
   --  needs two or three columns gives Length "points" (or "std_dev" for
   --  the uncertainties) first, when the column count is wrong.

   type Grid_Std_Dev (Strengths_Length, Points_Length, Axes : Natural) is
   record
      Strengths : Nd.Complex_Array (1 .. Strengths_Length);
      Points    : Point_Array (1 .. Points_Length, 1 .. Axes);
   end record;
   --  Independent standard uncertainties for a tensor transform (the Rust
   --  GridStdDev). Strengths has one real and imaginary uncertainty for each
   --  sample, or one pair for all samples. Points has one row for each
   --  point, or one row for all points, with one standard uncertainty in
   --  radians for each axis. Position propagation uses the first
   --  derivative. Strength propagation is exact up to transform error.

   type Length_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The result of a function that gives a length.

   function Nufft_Grid_Scratch_Len
     (Shape : Shape_Array; Eps : Real) return Length_Result;
   --  The number of complex scratch items for a two- or three-dimensional
   --  shape: the cells of the oversampled grid plus the longest axis. All
   --  grid functions, including the uncertainty forms, use this size. More
   --  scratch is accepted.
   --  Units: Eps is a relative tolerance without unit; the size is a count
   --  of complex items.
   --  Errors, in this order: Invalid_Input "shape" for a count of axes other
   --  than two or three and for a zero axis; Overflow
   --  "nufft_grid_scratch_len" when the modes exceed 2**32 - 1; for each
   --  axis, the errors of Line.Nufft_Scratch_Len with 2 n + 1 modes (Eps);
   --  Overflow "nufft_grid_scratch_len" when the cells do not fit in a
   --  Natural (Rust allows more).

   function Nufft1_2D
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_2;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  The type 1 sum in 2 dimensions (points to modes), fast:
   --  Output (i) = sum over j of Strengths (j) * e^(+-i k . Points (j)) with
   --  k = (k1, k2), k1 = i / Shape (2) - Shape (1) / 2 and so on, to the
   --  tolerance Eps.
   --  Units: Points are angles in radians, reduced modulo 2 pi.
   --  Errors, in this order: Length "points" (not two columns); Invalid_Input
   --  "shape" or Overflow; Length "strengths"; Length "out"; Invalid_Input
   --  "points"; Invalid_Input "strengths"; those of Nufft_Grid_Scratch_Len;
   --  Length "scratch". Output is then unchanged.

   function Nufft1_2D_U
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_2;
      Std_Dev   : Grid_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  Nufft1_2D plus the variance of each mode. Output has the same bits as
   --  Nufft1_2D. The strength part is exact; the position part is the first
   --  derivative: variance += (k p)**2 times the squared parts of c.
   --  Units: the variances have the square of the unit of the strengths.
   --  Errors, in this order: those of Nufft1_2D (without Output change);
   --  Length "std_dev" (not one or the right count) or Invalid_Input
   --  "std_dev" (negative or not finite); Length "variance".

   function Nufft2_2D
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_2;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status;
   --  The type 2 sum in 2 dimensions (modes to points), fast:
   --  Output (j) = sum over i of Modes (i) * e^(+-i k . Points (j)), to the
   --  tolerance Eps.
   --  Units: Points are angles in radians, with period 2 pi.
   --  Errors, in this order: Length "points"; Invalid_Input "shape" or
   --  Overflow; Length "modes"; Length "out" (not one for each point);
   --  Invalid_Input "points"; Invalid_Input "modes"; those of
   --  Nufft_Grid_Scratch_Len; Length "scratch". Output is then unchanged.

   function Nufft2_2D_U
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_2;
      Std_Dev  : Grid_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status;
   --  Nufft2_2D plus the variance of each point. Output has the same bits as
   --  Nufft2_2D. The mode part is exact; the position part is the first
   --  derivative.
   --  Units: the variances have the square of the unit of the modes.
   --  Errors, in this order: those of Nufft2_2D; "std_dev" as in
   --  Nufft1_2D_U; Length "variance".

   function Nufft1_3D
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_3;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  The type 1 sum in 3 dimensions, as Nufft1_2D with three axes.
   --  Units and errors: as Nufft1_2D, with three columns in Points.

   function Nufft1_3D_U
     (Points    : Point_Array;
      Strengths : Nd.Complex_Array;
      Shape     : Shape_3;
      Std_Dev   : Grid_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  Nufft1_3D plus the variance of each mode, as Nufft1_2D_U.
   --  Units and errors: as Nufft1_2D_U, with three columns.

   function Nufft2_3D
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_3;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status;
   --  The type 2 sum in 3 dimensions, as Nufft2_2D with three axes.
   --  Units and errors: as Nufft2_2D, with three columns in Points.

   function Nufft2_3D_U
     (Points   : Point_Array;
      Modes    : Nd.Complex_Array;
      Shape    : Shape_3;
      Std_Dev  : Grid_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status;
   --  Nufft2_3D plus the variance of each point, as Nufft2_2D_U.
   --  Units and errors: as Nufft2_2D_U, with three columns.

end Ricemath_Nufft.Grid;
