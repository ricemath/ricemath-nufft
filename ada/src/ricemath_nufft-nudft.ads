--  The non-uniform transform of type 1 in one dimension by its defining sum
--  (src/nudft.rs).

with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Types;

generic
   type Real is digits <>;
   with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   with package Ty is new Ricemath_Nufft.Types (Real);
package Ricemath_Nufft.Nudft with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   type Real_Array is array (Positive range <>) of Real;
   type Complex_Array is array (Positive range <>) of Ty.Complex;
   type Variance_Array is array (Positive range <>) of Ty.Complex_Variance;

   type Input_Std_Dev (Strengths_Length, Points_Length : Natural) is record
      Strengths : Complex_Array (1 .. Strengths_Length);
      Points    : Real_Array (1 .. Points_Length);
   end record;
   --  The standard uncertainties of the inputs of Nudft1_Direct_U. Each list
   --  has one item for each point, or one item for all points. Strengths
   --  holds the real and the imaginary part of each strength; Points holds
   --  each position in radians (one 0.0 for exact positions). All errors are
   --  independent.

   function Nudft1_Direct
     (Points    : Real_Array;
      Strengths : Complex_Array;
      Exponent  : Sign;
      Output    : in out Complex_Array) return Status;
   --  The type 1 transform (points to modes) by the defining sum:
   --  Output (i) = sum over j of Strengths (j) * e^(-+i k Points (j)) with
   --  k = i - Output'Length / 2 (i from 0). Minus gives e^(-i k x), Plus
   --  gives e^(i k x).
   --  Units: Points are angles in radians with period 2 pi; the modes k
   --  rise; the work is Points'Length * Output'Length. With no points the
   --  result is 0.
   --  Errors: Length "strengths" when its length differs from Points; Length
   --  "out" when Output is empty (Rust also fails above 2^32 - 1 items,
   --  which Natural cannot hold); Invalid_Input "points" or "strengths" when
   --  a value is not finite. Output is then unchanged.

   function Nudft1_Direct_U
     (Points    : Real_Array;
      Strengths : Complex_Array;
      Std_Dev   : Input_Std_Dev;
      Exponent  : Sign;
      Output    : in out Complex_Array;
      Variance  : in out Variance_Array) return Status;
   --  Nudft1_Direct plus the variance of each output. The sum is linear in
   --  the strengths, so their part is exact; the part of the positions is
   --  the first derivative (good when k times the uncertainty is small
   --  against 1). Output has the same bits as Nudft1_Direct.
   --  Formula: with w = e^(-+i k x), a = sre**2, b = sim**2, term = c * w,
   --  d = -(k p term.im), e = k p term.re:
   --  var.re += a w.re**2 + b w.im**2 + d**2;
   --  var.im += a w.im**2 + b w.re**2 + e**2;
   --  cov += (a - b) w.re w.im + d e.
   --  Units: the variances have the square of the unit of the strengths.
   --  Errors: those of Nudft1_Direct, and Length or Invalid_Input named
   --  "std_dev", "point_std_dev" or "variance" when a length is wrong or a
   --  value is negative or not finite. The outputs are then unchanged.

end Ricemath_Nufft.Nudft;
