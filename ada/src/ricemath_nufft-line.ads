--  The one-dimensional fast sums with an exponential-of-semicircle kernel
--  (src/line.rs).

with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;

generic
   type Real is digits <>;
   with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   with package Ty is new Ricemath_Nufft.Types (Real);
   with package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
package Ricemath_Nufft.Line with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   type Length_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The result of a function that gives a length.

   Node_Steps : constant := 256;
   Max_Width  : constant := 32;
   --  The kernel width is at most 19 for the allowed tolerances.

   type Nodes is private;
   --  Quadrature nodes of the Fourier integral. They depend only on the
   --  kernel width, so a call computes them once.

   type Index_Array is array (0 .. Max_Width) of Natural;
   type Weight_Array is array (0 .. Max_Width) of Real;

   type Taps is record
      Index  : Index_Array;
      Weight : Weight_Array;
   end record;
   --  The grid cells and the kernel weights around one point.

   function Angle (X : Real) return Long_Float;
   --  Reduce a position X to (-2 pi, 2 pi) with the Rust operator %.

   function Make_Nodes (Width : Natural) return Nodes;
   --  The quadrature nodes for a kernel width.

   function Response
     (K : Long_Float; Len : Natural; N : Nodes) return Long_Float;
   --  The Fourier integral of the kernel at the frequency K on a grid of
   --  Len cells.

   procedure Stencil (X : Real; Len, Width : Natural; Result : out Taps);
   --  The Width + 1 cells and the kernel weights around the position X on a
   --  periodic grid of Len cells.

   type Geometry_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Width : Natural := 0;
            Grid  : Natural := 0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The kernel width and the grid length, or the error.

   function Geometry
     (N : Long_Long_Integer; Eps : Real) return Geometry_Result;
   --  The kernel width and the smallest grid length for N modes.

   function Work
     (Scratch_Length : Natural; N : Long_Long_Integer; Eps : Real)
      return Geometry_Result;
   --  Geometry, and a check that the scratch holds the grid (Length
   --  "scratch").

   function Output_Len
     (Found : Natural; Expected : Natural; Name : String) return Status;
   --  Length Name when Found differs from Expected.

   function Check_Inputs
     (Points   : Nd.Real_Array;
      Values   : Nd.Complex_Array;
      Expected : Natural;
      Name     : String) return Status;
   --  Length Name, then Invalid_Input "points", then Invalid_Input Name.

   function Deviations
     (Std_Dev : Nd.Input_Std_Dev; Samples, Points : Natural) return Status;
   --  The checks of the uncertainty lists (Length or Invalid_Input
   --  "std_dev").

   function Interpolate
     (X : Real; Grid : Nd.Complex_Array; Width : Natural) return Ty.Complex;
   --  Interpolate the Fourier grid at the position X.

   function Coefficient
     (Grid : Nd.Complex_Array; I, Middle : Natural; Table : Nodes)
      return Ty.Complex;
   --  Deconvolve the Fourier coefficient of mode I.

   procedure Mode_Plain
     (Values   : Nd.Complex_Array;
      Exponent : Sign;
      Width    : Natural;
      Grid     : in out Nd.Complex_Array);
   --  Fill Grid with the deconvolved Values and take its Fourier sum.

   function Nufft_Scratch_Len (N : Natural; Eps : Real) return Length_Result;
   --  The number of complex scratch items for N rising modes: twice the next
   --  power of two of max (N, kernel width). For Nufft1_U ask for 2 N + 1
   --  modes. The other functions need N modes. More scratch is accepted.
   --  Units: Eps is a relative tolerance without unit.
   --  Errors: Invalid_Input "eps" when Eps is not finite or lies outside
   --  [1e-12, 0.1] (Long_Float) or [1e-5, 0.1] (Float); Invalid_Input
   --  "modes" when N is 0; Overflow "nufft_scratch_len" when the grid does
   --  not fit in 32 bits.

   function Nufft1
     (Points    : Nd.Real_Array;
      Strengths : Nd.Complex_Array;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  The type 1 sum (points to modes), fast:
   --  Output (i) = sum over j of Strengths (j) * e^(+-i k Points (j)) with
   --  k = i - Output'Length / 2 (i from 0), to the tolerance Eps.
   --  Units: Points are angles in radians, reduced modulo 2 pi.
   --  Errors, in this order: Length "strengths"; Invalid_Input "points";
   --  Invalid_Input "strengths"; Invalid_Input "out" (empty); those of
   --  Nufft_Scratch_Len with N = Output'Length; Length "scratch" (too
   --  short). Output is then unchanged.

   function Nufft2
     (Points   : Nd.Real_Array;
      Modes    : Nd.Complex_Array;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Scratch  : in out Nd.Complex_Array) return Status;
   --  The type 2 sum (modes to points), fast:
   --  Output (j) = sum over k of Modes (k) * e^(+-i k Points (j)) with
   --  k = i - Modes'Length / 2, to the tolerance Eps.
   --  Units: Points are angles in radians, with period 2 pi.
   --  Errors, in this order: Invalid_Input "points"; Invalid_Input "modes";
   --  Length "out" (not one item for each point); those of
   --  Nufft_Scratch_Len with N = Modes'Length (Invalid_Input "modes" when
   --  empty); Length "scratch". Output is then unchanged.

   function Nudft2_Direct
     (Points   : Nd.Real_Array;
      Modes    : Nd.Complex_Array;
      Exponent : Sign;
      Output   : in out Nd.Complex_Array) return Status;
   --  The type 2 sum by its defining sum, in Long_Float angles:
   --  Output (j) = sum over i of Modes (i) * e^(+-i k Points (j)) with
   --  k = i - Modes'Length / 2. Points are reduced modulo 2 pi.
   --  Errors, in this order: Invalid_Input "points"; Invalid_Input "modes";
   --  Length "out"; Invalid_Input "modes" when Modes is empty.

   function Nufft1_U
     (Points    : Nd.Real_Array;
      Strengths : Nd.Complex_Array;
      Std_Dev   : Nd.Input_Std_Dev;
      Exponent  : Sign;
      Eps       : Real;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  Nufft1 plus the variance of each mode. Output has the same bits as
   --  Nufft1. The strength part is exact; the position part is the first
   --  derivative: variance += (k p)**2 times the squared parts of c.
   --  Units: the variances have the square of the unit of the strengths.
   --  Scratch must hold Nufft_Scratch_Len (2 N + 1) items.
   --  Errors, in this order: Length or Invalid_Input "std_dev"; Length
   --  "variance"; those of Nufft_Scratch_Len and "scratch" for 2 N + 1
   --  modes; those of Nufft1. Output and Variance are then unchanged.

   function Nufft2_U
     (Points   : Nd.Real_Array;
      Modes    : Nd.Complex_Array;
      Std_Dev  : Nd.Input_Std_Dev;
      Exponent : Sign;
      Eps      : Real;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status;
   --  Nufft2 plus the variance of each point. Output has the same bits as
   --  Nufft2. The mode part is exact; the position part is the first
   --  derivative.
   --  Units: the variances have the square of the unit of the modes.
   --  Errors, in this order: Length or Invalid_Input "std_dev"; Length
   --  "variance"; those of Nufft2. Output and Variance are then unchanged.

private

   type Node_Array is array (0 .. Node_Steps) of Long_Float;

   type Nodes is record
      Half    : Long_Float;
      Sines   : Node_Array;
      Weights : Node_Array;
   end record;

end Ricemath_Nufft.Line;
