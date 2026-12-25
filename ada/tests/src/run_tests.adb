with Ada.Command_Line;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Nufft_Docs_Tests;
with Ricemath_Nufft_Fixture_Tests;
with Ricemath_Nufft_Grid_Tests;
with Ricemath_Nufft_Line_Tests;
with Ricemath_Nufft_Nudft_Tests;
with Ricemath_Nufft_Plan_Tests;
with Ricemath_Nufft_Targets_Tests;
with Ricemath_Nufft_Tests;

procedure Run_Tests is
   function Suite return AUnit.Test_Suites.Access_Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result  : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Item    : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Tests.Test;
      Second  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Fixture_Tests.Test;
      Third   : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Nudft_Tests.Test;
      Fourth  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Line_Tests.Test;
      Fifth   : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Grid_Tests.Test;
      Sixth   : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Plan_Tests.Test;
      Seventh : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Targets_Tests.Test;
      Eighth  : constant AUnit.Test_Cases.Test_Case_Access :=
        new Ricemath_Nufft_Docs_Tests.Test;
   begin
      Result.Add_Test (Item);
      Result.Add_Test (Second);
      Result.Add_Test (Third);
      Result.Add_Test (Fourth);
      Result.Add_Test (Fifth);
      Result.Add_Test (Sixth);
      Result.Add_Test (Seventh);
      Result.Add_Test (Eighth);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
