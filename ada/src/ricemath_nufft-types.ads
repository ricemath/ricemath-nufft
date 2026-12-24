--  The public structs and constants of src/, over one float type.

generic
   type Real is digits <>;
package Ricemath_Nufft.Types with
    SPARK_Mode => Off
    --  Float arithmetic: the generic type has no SPARK proof.
is

   type Complex is record
      Re : Real := 0.0;
      Im : Real := 0.0;
   end record;

   Complex_Zero : constant Complex := (Re => 0.0, Im => 0.0);

   type Complex_Variance is record
      Re         : Real := 0.0;
      Im         : Real := 0.0;
      Covariance : Real := 0.0;
   end record;

   Variance_Zero : constant Complex_Variance :=
     (Re => 0.0, Im => 0.0, Covariance => 0.0);

   type Polar is record
      Amplitude         : Real := 0.0;
      Amplitude_Std_Dev : Real := 0.0;
      Phase             : Real := 0.0;
      Phase_Std_Dev     : Real := 0.0;
   end record;

   type Real_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The result of a function that gives one number.

end Ricemath_Nufft.Types;
