--  Tests of src/uncertainty.rs and src/nudft.rs in Ada: the fixture replay in
--  Float and Long_Float, and the ports of tests/polar.rs and tests/nudft.rs.

with AUnit.Test_Cases;

package Ricemath_Nufft_Nudft_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   procedure Check_Replay_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Replay_Single (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Polar_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Nudft_Rules (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Examples (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;

end Ricemath_Nufft_Nudft_Tests;
