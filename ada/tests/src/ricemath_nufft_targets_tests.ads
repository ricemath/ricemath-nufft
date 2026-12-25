--  Tests of src/targets.rs in Ada: the fixture replay in Float and Long_Float,
--  and the ports of tests/targets.rs.

with AUnit.Test_Cases;

package Ricemath_Nufft_Targets_Tests is

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   procedure Check_Replay_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Replay_Single (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Rules_Double (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Check_Rules_Single (T : in out AUnit.Test_Cases.Test_Case'Class);

   overriding
   procedure Register_Tests (T : in out Test);

   overriding
   function Name (T : Test) return AUnit.Message_String;

end Ricemath_Nufft_Targets_Tests;
