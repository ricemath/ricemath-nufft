--  Plans: the points are sorted into grid cells one time, then used for many
--  vectors (src/plan.rs).

with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Line;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Types;

generic
   type Real is digits <>;
   with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   with package Ty is new Ricemath_Nufft.Types (Real);
   with package Nd is new Ricemath_Nufft.Nudft (Real, Ops, Ty);
   with package Ln is new Ricemath_Nufft.Line (Real, Ops, Ty, Nd);
package Ricemath_Nufft.Plan with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   type Index_Array is array (Positive range <>) of Natural;
   --  Point numbers, counted from 0, in the order of the grid cells.

   type Plan1 (Capacity : Natural) is record
      N      : Natural := 0;
      Eps    : Real := 0.0;
      Expo   : Sign := Plus;
      Layout : Mode_Order := Rising;
      Count  : Natural := 0;
      Points : Nd.Real_Array (1 .. Capacity) := [others => 0.0];
      Order  : Index_Array (1 .. Capacity) := [others => 0];
   end record;
   --  A plan for one-dimensional transforms of type 1 and 2 with the same
   --  points. Rust borrows the order buffer of the caller; here Capacity is
   --  the length of that buffer, and the plan keeps a copy of the points. The
   --  scratch is given to each call. The values can differ in the last bits
   --  from Line.Nufft1, because the sum has another order.

   function New_Plan
     (P              : in out Plan1;
      N              : Natural;
      Eps            : Real;
      Exponent       : Sign;
      Layout         : Mode_Order;
      Scratch_Length : Natural) return Status;
   --  Make a plan for N modes. Set the points next.
   --  Units: Eps is a relative tolerance without unit.
   --  Errors: Invalid_Input "modes" for N = 0, "eps" for a tolerance out of
   --  range, Length "scratch" when Scratch_Length is shorter than
   --  Line.Nufft_Scratch_Len (N, Eps).

   function Set_Points (P : in out Plan1; Points : Nd.Real_Array) return Status;
   --  Give a plan its points and sort them into grid cells one time (a
   --  stable sort on the cell of each point).
   --  Units: Points are angles in radians, with period 2 pi.
   --  Errors, in this order: Invalid_Input "points" when a point is not
   --  finite; Length "order" when the order buffer is shorter than Points;
   --  the errors of the geometry. On error the old points stay.

   function Execute1
     (P         : in out Plan1;
      Strengths : Nd.Complex_Array;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  Type 1: Output (k) = sum over j of Strengths (j) e^(+-i k Points (j)),
   --  in the mode order of the plan, k from -N/2.
   --  Units: radians; the result has the unit of the strengths.
   --  Errors, in this order: Length or Invalid_Input "strengths" (with
   --  Invalid_Input "points"); Length "out"; Length "scratch". Output is
   --  then unchanged.

   function Execute2
     (P       : in out Plan1;
      Modes   : Nd.Complex_Array;
      Output  : in out Nd.Complex_Array;
      Scratch : in out Nd.Complex_Array) return Status;
   --  Type 2: Output (j) = sum over k of Modes (k) e^(+-i k Points (j)),
   --  Modes in the mode order of the plan.
   --  Units: radians; the result has the unit of the modes.
   --  Errors, in this order: Length or Invalid_Input "modes"; Length "out";
   --  Length "scratch". Output is then unchanged.

   function Execute1_U
     (P         : in out Plan1;
      Strengths : Nd.Complex_Array;
      Std_Dev   : Nd.Input_Std_Dev;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  Execute1 plus the uncertainty of each mode, see Line.Nufft1_U. Output
   --  has the same bits as Execute1. The scratch must fit 2 N + 1 modes.
   --  Variance is in the mode order of the plan.
   --  Units: the variances have the square of the unit of the strengths.
   --  Errors: Length "out" first, then those of Line.Nufft1_U.

   function Execute2_U
     (P         : in out Plan1;
      Modes     : Nd.Complex_Array;
      Std_Dev   : Nd.Input_Std_Dev;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status;
   --  Execute2 plus the uncertainty of each output; Rising order only.
   --  Units: the variances have the square of the unit of the modes.
   --  Errors: Invalid_Input "mode_order" for FFT order, then those of
   --  Line.Nufft2_U.

   type Batch_Setup is record
      Count    : Natural := 0;
      Exponent : Sign := Plus;
      Eps      : Real := 0.0;
      Layout   : Mode_Order := Rising;
   end record;
   --  The shape of a batch: how many vectors, and how to transform each.

   function Nufft1_Batch
     (Points       : Nd.Real_Array;
      Strengths    : Nd.Complex_Array;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Scratch      : in out Nd.Complex_Array) return Status;
   --  Type 1 for Setup.Count vectors of strengths, one after the other, with
   --  the same points. Each result has Output'Length / Count items.
   --  Each vector gives the same bits as Execute1 for it alone.
   --  Units: as Execute1. Order_Length is the length of the order buffer.
   --  Errors, in this order: Invalid_Input "count" for 0; Length "out";
   --  Length "strengths" (Overflow "batch" for a product that does not fit);
   --  those of New_Plan, Set_Points and Execute1.

   function Nufft2_Batch
     (Points       : Nd.Real_Array;
      Modes        : Nd.Complex_Array;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Scratch      : in out Nd.Complex_Array) return Status;
   --  Type 2 for Setup.Count vectors of modes, with the same points. Each
   --  result has Points'Length items.
   --  Units: as Execute2.
   --  Errors, in this order: Invalid_Input "count" for 0; Length "modes";
   --  Length "out"; those of New_Plan, Set_Points and Execute2.

   function Nufft1_Batch_U
     (Points       : Nd.Real_Array;
      Strengths    : Nd.Complex_Array;
      Std_Dev      : Nd.Input_Std_Dev;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Variance     : in out Nd.Variance_Array;
      Scratch      : in out Nd.Complex_Array) return Status;
   --  Nufft1_Batch with one Std_Dev for all vectors. Position uncertainties
   --  must be zero, so Variance has one result of N items.
   --  Units: the variances have the square of the unit of the strengths.
   --  Errors: Invalid_Input "std_dev" for a point uncertainty that is not
   --  zero, then the list checks of "std_dev", then those of Nufft1_Batch,
   --  Length "variance", and Execute1_U.

   function Nufft2_Batch_U
     (Points       : Nd.Real_Array;
      Modes        : Nd.Complex_Array;
      Std_Dev      : Nd.Input_Std_Dev;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Variance     : in out Nd.Variance_Array;
      Scratch      : in out Nd.Complex_Array) return Status;
   --  Nufft2_Batch with one Std_Dev for all vectors, Rising order only.
   --  Variance has one result of Points'Length items.
   --  Units: the variances have the square of the unit of the modes.
   --  Errors: Invalid_Input "std_dev" for a point uncertainty that is not
   --  zero, then those of Nufft2_Batch, Invalid_Input "mode_order" for FFT
   --  order, and Execute2_U.

end Ricemath_Nufft.Plan;
