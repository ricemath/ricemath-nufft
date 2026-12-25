with Ada.Containers.Generic_Array_Sort;
with Ada.Numerics;
with Ricemath_Nufft.Fourier;

package body Ricemath_Nufft.Plan
  with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   package Ft is new Ricemath_Nufft.Fourier (Real, Ops, Ty, Nd);

   use type Ty.Complex;

   type Keyed is record
      Cell  : Natural;
      Point : Natural;
   end record;
   --  A point number and its grid cell.

   type Keyed_Array is array (Positive range <>) of Keyed;

   function Before (A, B : Keyed) return Boolean
   is (A.Cell < B.Cell or else (A.Cell = B.Cell and then A.Point < B.Point));
   --  Cell order; equal cells keep the order of the points (stable).

   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Positive, Keyed, Keyed_Array, Before);

   function Cell_Of (X : Real; Len : Natural) return Natural;
   function Start
     (P              : in out Plan1;
      Points         : Nd.Real_Array;
      N              : Natural;
      Setup          : Batch_Setup;
      Scratch_Length : Natural) return Status;
   procedure Rotate_Left (V : in out Nd.Variance_Array; K : Natural);
   function Batch_Len
     (Count, Each, Found : Natural; Name : String) return Status;
   function Shared (Std_Dev : Nd.Input_Std_Dev) return Status;

   function "+" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re + B.Re, Im => A.Im + B.Im);

   function "*" (A, B : Ty.Complex) return Ty.Complex
   is (Re => A.Re * B.Re - A.Im * B.Im, Im => A.Re * B.Im + A.Im * B.Re);

   function Fail (Item : Error) return Status
   is (Ok => False, Failure => Item);

   function Target (Layout : Mode_Order; I, N : Natural) return Natural
   is (case Layout is
         when Rising => I,
         when FFT    => (I + N - N / 2) mod N);
   --  The position in a vector in Layout of the Rising item I.

   function Cell_Of (X : Real; Len : Natural) return Natural is
      Position : Long_Float :=
        Ln.Angle (X) * Long_Float (Len) / (2.0 * Ada.Numerics.Pi);
   begin
      if Position < 0.0 then
         Position := Position + Long_Float (Len);
      end if;
      return Natural (Long_Float'Floor (Position));
   end Cell_Of;
   --  The grid cell of a position: floor (angle * len / 2 pi).

   function New_Plan
     (P              : in out Plan1;
      N              : Natural;
      Eps            : Real;
      Exponent       : Sign;
      Layout         : Mode_Order;
      Scratch_Length : Natural) return Status
   is
      W : constant Ln.Geometry_Result :=
        Ln.Work (Scratch_Length, Long_Long_Integer (N), Eps);
   begin
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      P.N := N;
      P.Eps := Eps;
      P.Expo := Exponent;
      P.Layout := Layout;
      P.Count := 0;
      return (Ok => True);
   end New_Plan;

   function Set_Points (P : in out Plan1; Points : Nd.Real_Array) return Status
   is
   begin
      for X of Points loop
         if not Ops.Is_Finite (X) then
            return Fail (Invalid_Input_Error ("points", "must be finite"));
         end if;
      end loop;
      if P.Capacity < Points'Length then
         return Fail (Length_Error ("order", Points'Length, P.Capacity));
      end if;
      declare
         G    : constant Ln.Geometry_Result :=
           Ln.Geometry (Long_Long_Integer (P.N), P.Eps);
         Keys : Keyed_Array (1 .. Points'Length);
      begin
         if not G.Ok then
            return Fail (G.Failure);
         end if;
         for I in Keys'Range loop
            Keys (I) :=
              (Cell  => Cell_Of (Points (Points'First + I - 1), G.Grid),
               Point => I - 1);
         end loop;
         Sort (Keys);
         for I in Keys'Range loop
            P.Order (I) := Keys (I).Point;
            P.Points (I) := Points (Points'First + I - 1);
         end loop;
         P.Count := Points'Length;
      end;
      return (Ok => True);
   end Set_Points;

   function Execute1
     (P         : in out Plan1;
      Strengths : Nd.Complex_Array;
      Output    : in out Nd.Complex_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is
      Checked : constant Status :=
        Ln.Check_Inputs
          (P.Points (1 .. P.Count), Strengths, P.Count, "strengths");
      Lengths : constant Status := Ln.Output_Len (Output'Length, P.N, "out");
      W       : Ln.Geometry_Result;
      T       : Ln.Taps;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if not Lengths.Ok then
         return Lengths;
      end if;
      W := Ln.Work (Scratch'Length, Long_Long_Integer (P.N), P.Eps);
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      declare
         Grid  : Nd.Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + W.Grid - 1);
         Table : constant Ln.Nodes := Ln.Make_Nodes (W.Width);
         C     : Ty.Complex;
      begin
         Grid := [others => Ty.Complex_Zero];
         for K in 1 .. P.Count loop
            declare
               J : constant Natural := P.Order (K);
            begin
               C := Strengths (Strengths'First + J);
               Ln.Stencil (P.Points (J + 1), W.Grid, W.Width, T);
               for Offset in 0 .. W.Width loop
                  Grid (Grid'First + T.Index (Offset)) :=
                    Grid (Grid'First + T.Index (Offset))
                    + C * (Re => T.Weight (Offset), Im => 0.0);
               end loop;
            end;
         end loop;
         Ft.Transform (Grid, P.Expo);
         for I in 0 .. P.N - 1 loop
            Output (Output'First + Target (P.Layout, I, P.N)) :=
              Ln.Coefficient (Grid, I, P.N / 2, Table);
         end loop;
      end;
      return (Ok => True);
   end Execute1;

   function Execute2
     (P       : in out Plan1;
      Modes   : Nd.Complex_Array;
      Output  : in out Nd.Complex_Array;
      Scratch : in out Nd.Complex_Array) return Status
   is
      Checked : constant Status :=
        Ln.Check_Inputs (P.Points (1 .. P.Count), Modes, P.N, "modes");
      Lengths : constant Status :=
        Ln.Output_Len (Output'Length, P.Count, "out");
      W       : Ln.Geometry_Result;
   begin
      if not Checked.Ok then
         return Checked;
      end if;
      if not Lengths.Ok then
         return Lengths;
      end if;
      W := Ln.Work (Scratch'Length, Long_Long_Integer (P.N), P.Eps);
      if not W.Ok then
         return Fail (W.Failure);
      end if;
      declare
         Grid   : Nd.Complex_Array renames
           Scratch (Scratch'First .. Scratch'First + W.Grid - 1);
         Sorted : Nd.Complex_Array (1 .. P.N);
      begin
         for I in 0 .. P.N - 1 loop
            Sorted (I + 1) := Modes (Modes'First + Target (P.Layout, I, P.N));
         end loop;
         Ln.Mode_Plain (Sorted, P.Expo, W.Width, Grid);
         for K in 1 .. P.Count loop
            declare
               J : constant Natural := P.Order (K);
            begin
               Output (Output'First + J) :=
                 Ln.Interpolate (P.Points (J + 1), Grid, W.Width);
            end;
         end loop;
      end;
      return (Ok => True);
   end Execute2;

   procedure Rotate_Left (V : in out Nd.Variance_Array; K : Natural) is
      Copy : constant Nd.Variance_Array := V;
   begin
      if V'Length = 0 then
         return;
      end if;
      for I in 0 .. V'Length - 1 loop
         V (V'First + I) := Copy (Copy'First + (I + K) mod V'Length);
      end loop;
   end Rotate_Left;
   --  Move the first K items of V to its end.

   function Execute1_U
     (P         : in out Plan1;
      Strengths : Nd.Complex_Array;
      Std_Dev   : Nd.Input_Std_Dev;
      Output    : in out Nd.Complex_Array;
      Variance  : in out Nd.Variance_Array;
      Scratch   : in out Nd.Complex_Array) return Status
   is
      Lengths : constant Status := Ln.Output_Len (Output'Length, P.N, "out");
   begin
      if not Lengths.Ok then
         return Lengths;
      end if;
      declare
         Done : constant Status :=
           Ln.Nufft1_U
             (P.Points (1 .. P.Count),
              Strengths,
              Std_Dev,
              P.Expo,
              P.Eps,
              Output,
              Variance,
              Scratch);
      begin
         if not Done.Ok then
            return Done;
         end if;
      end;
      Rotate_Left (Variance, (if P.Layout = FFT then P.N / 2 else 0));
      return Execute1 (P, Strengths, Output, Scratch);
   end Execute1_U;

   function Execute2_U
     (P        : in out Plan1;
      Modes    : Nd.Complex_Array;
      Std_Dev  : Nd.Input_Std_Dev;
      Output   : in out Nd.Complex_Array;
      Variance : in out Nd.Variance_Array;
      Scratch  : in out Nd.Complex_Array) return Status is
   begin
      if P.Layout /= Rising then
         return
           Fail
             (Invalid_Input_Error
                ("mode_order", "must be Rising for uncertainties"));
      end if;
      declare
         Done : constant Status :=
           Ln.Nufft2_U
             (P.Points (1 .. P.Count),
              Modes,
              Std_Dev,
              P.Expo,
              P.Eps,
              Output,
              Variance,
              Scratch);
      begin
         if not Done.Ok then
            return Done;
         end if;
      end;
      return Execute2 (P, Modes, Output, Scratch);
   end Execute2_U;

   function Batch_Len
     (Count, Each, Found : Natural; Name : String) return Status
   is
      Product : constant Long_Long_Integer :=
        Long_Long_Integer (Count) * Long_Long_Integer (Each);
   begin
      if Product > Long_Long_Integer (Natural'Last) then
         return Fail (Overflow_Error ("batch"));
      end if;
      return Ln.Output_Len (Found, Natural (Product), Name);
   end Batch_Len;
   --  Found must be Count times Each.

   function Zero_Count return Status
   is (Fail (Invalid_Input_Error ("count", "must not be zero")));

   function Shared (Std_Dev : Nd.Input_Std_Dev) return Status is
   begin
      for X of Std_Dev.Points loop
         if X /= 0.0 then
            return
              Fail
                (Invalid_Input_Error
                   ("std_dev", "point uncertainties must be zero in a batch"));
         end if;
      end loop;
      return (Ok => True);
   end Shared;
   --  The batch uncertainties must not depend on the vector.

   function Start
     (P              : in out Plan1;
      Points         : Nd.Real_Array;
      N              : Natural;
      Setup          : Batch_Setup;
      Scratch_Length : Natural) return Status
   is
      Made : constant Status :=
        New_Plan
          (P, N, Setup.Eps, Setup.Exponent, Setup.Layout, Scratch_Length);
   begin
      if not Made.Ok then
         return Made;
      end if;
      return Set_Points (P, Points);
   end Start;
   --  New_Plan, then Set_Points, for a batch.

   function Nufft1_Batch
     (Points       : Nd.Real_Array;
      Strengths    : Nd.Complex_Array;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Scratch      : in out Nd.Complex_Array) return Status
   is
      M : constant Natural := Points'Length;
   begin
      if Setup.Count = 0 then
         return Zero_Count;
      end if;
      declare
         N  : constant Natural := Output'Length / Setup.Count;
         S1 : constant Status :=
           Batch_Len (Setup.Count, N, Output'Length, "out");
         S2 : constant Status :=
           Batch_Len (Setup.Count, M, Strengths'Length, "strengths");
         P  : Plan1 (Order_Length);
      begin
         if not S1.Ok then
            return S1;
         end if;
         if not S2.Ok then
            return S2;
         end if;
         declare
            S3 : constant Status :=
              New_Plan
                (P,
                 N,
                 Setup.Eps,
                 Setup.Exponent,
                 Setup.Layout,
                 Scratch'Length);
         begin
            if not S3.Ok then
               return S3;
            end if;
         end;
         declare
            S4 : constant Status := Set_Points (P, Points);
         begin
            if not S4.Ok then
               return S4;
            end if;
         end;
         for K in 0 .. Setup.Count - 1 loop
            declare
               Done : constant Status :=
                 Execute1
                   (P,
                    Strengths
                      (Strengths'First
                       + K * M
                       .. Strengths'First + (K + 1) * M - 1),
                    Output
                      (Output'First + K * N .. Output'First + (K + 1) * N - 1),
                    Scratch);
            begin
               if not Done.Ok then
                  return Done;
               end if;
            end;
         end loop;
      end;
      return (Ok => True);
   end Nufft1_Batch;

   function Nufft2_Batch
     (Points       : Nd.Real_Array;
      Modes        : Nd.Complex_Array;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Scratch      : in out Nd.Complex_Array) return Status
   is
      M : constant Natural := Points'Length;
   begin
      if Setup.Count = 0 then
         return Zero_Count;
      end if;
      declare
         N  : constant Natural := Modes'Length / Setup.Count;
         S1 : constant Status :=
           Batch_Len (Setup.Count, N, Modes'Length, "modes");
         S2 : constant Status :=
           Batch_Len (Setup.Count, M, Output'Length, "out");
         P  : Plan1 (Order_Length);
      begin
         if not S1.Ok then
            return S1;
         end if;
         if not S2.Ok then
            return S2;
         end if;
         declare
            S3 : constant Status :=
              New_Plan
                (P,
                 N,
                 Setup.Eps,
                 Setup.Exponent,
                 Setup.Layout,
                 Scratch'Length);
         begin
            if not S3.Ok then
               return S3;
            end if;
         end;
         declare
            S4 : constant Status := Set_Points (P, Points);
         begin
            if not S4.Ok then
               return S4;
            end if;
         end;
         for K in 0 .. Setup.Count - 1 loop
            declare
               Done : constant Status :=
                 Execute2
                   (P,
                    Modes
                      (Modes'First + K * N .. Modes'First + (K + 1) * N - 1),
                    Output
                      (Output'First + K * M .. Output'First + (K + 1) * M - 1),
                    Scratch);
            begin
               if not Done.Ok then
                  return Done;
               end if;
            end;
         end loop;
      end;
      return (Ok => True);
   end Nufft2_Batch;

   function Nufft1_Batch_U
     (Points       : Nd.Real_Array;
      Strengths    : Nd.Complex_Array;
      Std_Dev      : Nd.Input_Std_Dev;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Variance     : in out Nd.Variance_Array;
      Scratch      : in out Nd.Complex_Array) return Status
   is
      M : constant Natural := Points'Length;
      Q : constant Status := Shared (Std_Dev);
   begin
      if not Q.Ok then
         return Q;
      end if;
      declare
         D : constant Status := Ln.Deviations (Std_Dev, M, M);
      begin
         if not D.Ok then
            return D;
         end if;
      end;
      if Setup.Count = 0 then
         return Zero_Count;
      end if;
      declare
         N  : constant Natural := Output'Length / Setup.Count;
         S1 : constant Status :=
           Batch_Len (Setup.Count, N, Output'Length, "out");
         S2 : constant Status :=
           Batch_Len (Setup.Count, M, Strengths'Length, "strengths");
         S3 : constant Status :=
           Ln.Output_Len (Variance'Length, N, "variance");
         P  : Plan1 (Order_Length);
      begin
         if not S1.Ok then
            return S1;
         end if;
         if not S2.Ok then
            return S2;
         end if;
         if not S3.Ok then
            return S3;
         end if;
         declare
            S4 : constant Status :=
              Start (P, Points, N, Setup, Scratch'Length);
         begin
            if not S4.Ok then
               return S4;
            end if;
         end;
         for K in 0 .. Setup.Count - 1 loop
            declare
               Part : constant Nd.Complex_Array :=
                 Strengths
                   (Strengths'First
                    + K * M
                    .. Strengths'First + (K + 1) * M - 1);
               Slot : Nd.Complex_Array renames
                 Output
                   (Output'First + K * N .. Output'First + (K + 1) * N - 1);
               Done : constant Status :=
                 (if K = 0
                  then Execute1_U (P, Part, Std_Dev, Slot, Variance, Scratch)
                  else Execute1 (P, Part, Slot, Scratch));
            begin
               if not Done.Ok then
                  return Done;
               end if;
            end;
         end loop;
      end;
      return (Ok => True);
   end Nufft1_Batch_U;

   function Nufft2_Batch_U
     (Points       : Nd.Real_Array;
      Modes        : Nd.Complex_Array;
      Std_Dev      : Nd.Input_Std_Dev;
      Setup        : Batch_Setup;
      Order_Length : Natural;
      Output       : in out Nd.Complex_Array;
      Variance     : in out Nd.Variance_Array;
      Scratch      : in out Nd.Complex_Array) return Status
   is
      M : constant Natural := Points'Length;
      Q : constant Status := Shared (Std_Dev);
   begin
      if not Q.Ok then
         return Q;
      end if;
      if Setup.Count = 0 then
         return Zero_Count;
      end if;
      declare
         N  : constant Natural := Modes'Length / Setup.Count;
         S1 : constant Status :=
           Batch_Len (Setup.Count, N, Modes'Length, "modes");
         S2 : constant Status :=
           Batch_Len (Setup.Count, M, Output'Length, "out");
         P  : Plan1 (Order_Length);
      begin
         if not S1.Ok then
            return S1;
         end if;
         if not S2.Ok then
            return S2;
         end if;
         if Setup.Layout /= Rising then
            return
              Fail
                (Invalid_Input_Error
                   ("mode_order", "must be Rising for uncertainties"));
         end if;
         declare
            S3 : constant Status :=
              New_Plan
                (P, N, Setup.Eps, Setup.Exponent, Rising, Scratch'Length);
         begin
            if not S3.Ok then
               return S3;
            end if;
         end;
         declare
            S4 : constant Status := Set_Points (P, Points);
         begin
            if not S4.Ok then
               return S4;
            end if;
         end;
         for K in 0 .. Setup.Count - 1 loop
            declare
               Part : constant Nd.Complex_Array :=
                 Modes (Modes'First + K * N .. Modes'First + (K + 1) * N - 1);
               Slot : Nd.Complex_Array renames
                 Output
                   (Output'First + K * M .. Output'First + (K + 1) * M - 1);
               Done : constant Status :=
                 (if K = 0
                  then Execute2_U (P, Part, Std_Dev, Slot, Variance, Scratch)
                  else Execute2 (P, Part, Slot, Scratch));
            begin
               if not Done.Ok then
                  return Done;
               end if;
            end;
         end loop;
      end;
      return (Ok => True);
   end Nufft2_Batch_U;

end Ricemath_Nufft.Plan;
