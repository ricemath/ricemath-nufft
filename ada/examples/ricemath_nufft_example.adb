with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Grid;
with Ricemath_Nufft.Line;
with Ricemath_Nufft.Nudft;
with Ricemath_Nufft.Plan;
with Ricemath_Nufft.Targets;
with Ricemath_Nufft.Types;
with Ricemath_Nufft.Uncertainty;

package body Ricemath_Nufft_Example is

   use Ada.Long_Float_Text_IO;
   use Ada.Text_IO;
   use Ricemath_Nufft;

   package Ops is new Ricemath_Nufft.Float_Ops (Long_Float);
   package Ty is new Ricemath_Nufft.Types (Long_Float);
   package Nd is new Ricemath_Nufft.Nudft (Long_Float, Ops, Ty);
   package Ln is new Ricemath_Nufft.Line (Long_Float, Ops, Ty, Nd);
   package Gr is new Ricemath_Nufft.Grid (Long_Float, Ops, Ty, Nd);
   package Tg is new Ricemath_Nufft.Targets (Long_Float, Ops, Ty, Nd, Ln, Gr);
   package Pl is new Ricemath_Nufft.Plan (Long_Float, Ops, Ty, Nd, Ln);
   package Un is new Ricemath_Nufft.Uncertainty (Long_Float, Ops, Ty);

   Eps          : constant Long_Float := 1.0E-9;
   Points       : constant Nd.Real_Array := [0.1, 0.9, 1.7, 2.5, 3.3, 4.1];
   Strengths    : constant Nd.Complex_Array :=
     [(1.0, 0.0),
      (0.5, 0.5),
      (0.0, 1.0),
      (-0.5, 0.5),
      (-1.0, 0.0),
      (0.5, -0.5)];
   Modes        : constant Nd.Complex_Array :=
     [for I in 1 .. 8 => (Long_Float (I), 0.0)];
   Std          : constant Nd.Input_Std_Dev :=
     (Strengths_Length => 1,
      Points_Length    => 1,
      Strengths        => [(0.01, 0.01)],
      Points           => [0.001]);
   Output       : Nd.Complex_Array (1 .. 8);
   Variance     : Nd.Variance_Array (1 .. 8);
   Output_6     : Nd.Complex_Array (1 .. 6);
   Variance_6   : Nd.Variance_Array (1 .. 6);
   Scratch      : Nd.Complex_Array (1 .. 40_000);
   Points_2D    : constant Gr.Point_Array :=
     [[0.1, 0.2], [0.9, 1.1], [1.7, 2.3], [2.5, 0.4]];
   Points_3D    : constant Gr.Point_Array :=
     [[0.1, 0.2, 0.3], [0.9, 1.1, 1.3], [1.7, 2.3, 0.5], [2.5, 0.4, 1.9]];
   Targets_2D   : constant Gr.Point_Array :=
     [[0.5, 0.5], [1.0, -1.0], [2.0, 0.0]];
   Strengths_4  : constant Nd.Complex_Array :=
     [(1.0, 0.0), (0.5, 0.5), (0.0, 1.0), (-0.5, 0.5)];
   Modes_16     : constant Nd.Complex_Array :=
     [for I in 1 .. 16 => (Long_Float (I) / 16.0, 0.0)];
   Strengths_12 : constant Nd.Complex_Array :=
     [for I in 1 .. 12 => (Long_Float (I), 0.0)];
   Grid_Std_2D  : constant Gr.Grid_Std_Dev :=
     (Strengths_Length => 1,
      Points_Length    => 1,
      Axes             => 2,
      Strengths        => [(0.01, 0.01)],
      Points           => [[0.001, 0.001]]);
   Grid_Std_3D  : constant Gr.Grid_Std_Dev :=
     (Strengths_Length => 1,
      Points_Length    => 1,
      Axes             => 3,
      Strengths        => [(0.01, 0.01)],
      Points           => [[0.001, 0.001, 0.001]]);
   Std_Zero     : constant Nd.Input_Std_Dev :=
     (Strengths_Length => 1,
      Points_Length    => 1,
      Strengths        => [(0.01, 0.01)],
      Points           => [0.0]);
   Output_16    : Nd.Complex_Array (1 .. 16);
   Variance_16  : Nd.Variance_Array (1 .. 16);
   Output_12    : Nd.Complex_Array (1 .. 12);
   Output_4     : Nd.Complex_Array (1 .. 4);
   Variance_4   : Nd.Variance_Array (1 .. 4);
   Output_3     : Nd.Complex_Array (1 .. 3);
   Variance_3   : Nd.Variance_Array (1 .. 3);

   procedure Show (Item : Ty.Complex);
   --  Print the real and the imaginary part.

   procedure Show_Variance (Item : Ty.Complex_Variance);
   --  Print the two variances and the covariance.

   procedure Report (Item : Status);
   --  Print the text of an error; print nothing for a success.

   procedure Quick_Start;
   --  The first call and the error case.

   procedure Direct_Sums;
   --  The direct sum, Polar and Message.

   procedure Line_Sums;
   --  The one-dimensional fast sums.

   procedure Grid_2D_Sums;
   --  The two-dimensional fast sums.

   procedure Grid_3D_Sums;
   --  The three-dimensional fast sums.

   procedure Target_Sums;
   --  The sums of type 3.

   procedure Plans;
   --  A plan, set up and executed.

   procedure Batches;
   --  Many vectors with the same points.

   procedure Show (Item : Ty.Complex) is
   begin
      Put (Item.Re);
      Put (' ');
      Put (Item.Im);
      New_Line;
   end Show;

   procedure Show_Variance (Item : Ty.Complex_Variance) is
   begin
      Put (Item.Re);
      Put (' ');
      Put (Item.Im);
      Put (' ');
      Put (Item.Covariance);
      New_Line;
   end Show_Variance;

   procedure Report (Item : Status) is
   begin
      if not Item.Ok then
         Put_Line ("error: " & Message (Item.Failure));
      end if;
   end Report;

   procedure Quick_Start is
   begin
      Report (Ln.Nufft1 (Points, Strengths, Plus, Eps, Output, Scratch));
      Show (Output (1));
      Report (Ln.Nufft1 (Points, Strengths, Plus, 2.0, Output, Scratch));
   end Quick_Start;

   procedure Direct_Sums is
   begin
      Report (Nd.Nudft1_Direct (Points, Strengths, Plus, Output));
      Show (Output (1));
      Report
        (Nd.Nudft1_Direct_U (Points, Strengths, Std, Plus, Output, Variance));
      Show_Variance (Variance (1));
      declare
         Result : constant Un.Polar_Result :=
           Un.Polar ((3.0, 4.0), (0.01, 0.04, 0.0));
      begin
         if Result.Ok then
            Put (Result.Value.Amplitude);
            Put (' ');
            Put (Result.Value.Phase);
            New_Line;
         end if;
      end;
      Put_Line (Message (Length_Error ("out", 8, 6)));
   end Direct_Sums;

   procedure Line_Sums is
   begin
      Put_Line (Natural'Image (Ln.Nufft_Scratch_Len (8, Eps).Value));
      Report (Ln.Nufft1 (Points, Strengths, Plus, Eps, Output, Scratch));
      Show (Output (1));
      Report (Ln.Nufft2 (Points, Modes, Plus, Eps, Output_6, Scratch));
      Show (Output_6 (1));
      Report (Ln.Nudft2_Direct (Points, Modes, Plus, Output_6));
      Show (Output_6 (1));
      Report
        (Ln.Nufft1_U
           (Points, Strengths, Std, Plus, Eps, Output, Variance, Scratch));
      Show_Variance (Variance (1));
      Report
        (Ln.Nufft2_U
           (Points, Modes, Std, Plus, Eps, Output_6, Variance_6, Scratch));
      Show_Variance (Variance_6 (1));
   end Line_Sums;

   procedure Grid_2D_Sums is
   begin
      Put_Line (Natural'Image (Gr.Nufft_Grid_Scratch_Len ([4, 4], Eps).Value));
      Report
        (Gr.Nufft1_2D
           (Points_2D, Strengths_4, [4, 4], Plus, Eps, Output_16, Scratch));
      Show (Output_16 (1));
      Report
        (Gr.Nufft1_2D_U
           (Points_2D,
            Strengths_4,
            [4, 4],
            Grid_Std_2D,
            Plus,
            Eps,
            Output_16,
            Variance_16,
            Scratch));
      Show_Variance (Variance_16 (1));
      Report
        (Gr.Nufft2_2D
           (Points_2D, Modes_16, [4, 4], Plus, Eps, Output_4, Scratch));
      Show (Output_4 (1));
      Report
        (Gr.Nufft2_2D_U
           (Points_2D,
            Modes_16,
            [4, 4],
            Grid_Std_2D,
            Plus,
            Eps,
            Output_4,
            Variance_4,
            Scratch));
      Show_Variance (Variance_4 (1));
   end Grid_2D_Sums;

   procedure Grid_3D_Sums is
   begin
      Report
        (Gr.Nufft1_3D
           (Points_3D, Strengths_4, [4, 2, 2], Plus, Eps, Output_16, Scratch));
      Show (Output_16 (1));
      Report
        (Gr.Nufft1_3D_U
           (Points_3D,
            Strengths_4,
            [4, 2, 2],
            Grid_Std_3D,
            Plus,
            Eps,
            Output_16,
            Variance_16,
            Scratch));
      Show_Variance (Variance_16 (1));
      Report
        (Gr.Nufft2_3D
           (Points_3D, Modes_16, [4, 2, 2], Plus, Eps, Output_4, Scratch));
      Show (Output_4 (1));
      Report
        (Gr.Nufft2_3D_U
           (Points_3D,
            Modes_16,
            [4, 2, 2],
            Grid_Std_3D,
            Plus,
            Eps,
            Output_4,
            Variance_4,
            Scratch));
      Show_Variance (Variance_4 (1));
   end Grid_3D_Sums;

   procedure Target_Sums is
   begin
      Put_Line
        (Natural'Image
           (Tg.Nufft3_Scratch_Len (Points_2D, Targets_2D, Eps).Value));
      Report
        (Tg.Nufft3
           (Points_2D, Strengths_4, Targets_2D, Plus, Eps, Output_3, Scratch));
      Show (Output_3 (1));
      Report
        (Tg.Nufft3_U
           (Points_2D,
            Strengths_4,
            Targets_2D,
            Grid_Std_2D,
            Plus,
            Eps,
            Output_3,
            Variance_3,
            Scratch));
      Put (Variance_3 (1).Re);
      New_Line;
   end Target_Sums;

   procedure Plans is
      P : Pl.Plan1 (6);
   begin
      Report (Pl.New_Plan (P, 8, Eps, Plus, Rising, Scratch'Length));
      Report (Pl.Set_Points (P, Points));
      Report (Pl.Execute1 (P, Strengths, Output, Scratch));
      Show (Output (1));
      Report (Pl.Execute2 (P, Modes, Output_6, Scratch));
      Show (Output_6 (1));
      Report (Pl.Execute1_U (P, Strengths, Std, Output, Variance, Scratch));
      Show_Variance (Variance (1));
      Report (Pl.Execute2_U (P, Modes, Std, Output_6, Variance_6, Scratch));
      Show_Variance (Variance_6 (1));
   end Plans;

   procedure Batches is
      Setup : constant Pl.Batch_Setup := (2, Plus, Eps, Rising);
   begin
      Report
        (Pl.Nufft1_Batch (Points, Strengths_12, Setup, 6, Output_16, Scratch));
      Show (Output_16 (9));
      Report
        (Pl.Nufft2_Batch (Points, Modes_16, Setup, 6, Output_12, Scratch));
      Show (Output_12 (7));
      Report
        (Pl.Nufft1_Batch_U
           (Points,
            Strengths_12,
            Std_Zero,
            Setup,
            6,
            Output_16,
            Variance,
            Scratch));
      Show_Variance (Variance (1));
      Report
        (Pl.Nufft2_Batch_U
           (Points,
            Modes_16,
            Std_Zero,
            Setup,
            6,
            Output_12,
            Variance_6,
            Scratch));
      Show_Variance (Variance_6 (1));
   end Batches;

   procedure Run is
   begin
      Default_Fore := 1;
      Default_Aft := 6;
      Default_Exp := 0;
      Quick_Start;
      Direct_Sums;
      Line_Sums;
      Grid_2D_Sums;
      Grid_3D_Sums;
      Target_Sums;
      Plans;
      Batches;
   end Run;

end Ricemath_Nufft_Example;
