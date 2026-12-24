--  The uncertainty of a complex output, and the step from there to amplitude
--  and phase (src/uncertainty.rs). The record types are in Types.

with Ricemath_Nufft.Float_Ops;
with Ricemath_Nufft.Types;

generic
   type Real is digits <>;
   with package Ops is new Ricemath_Nufft.Float_Ops (Real);
   with package Ty is new Ricemath_Nufft.Types (Real);
package Ricemath_Nufft.Uncertainty with
    SPARK_Mode => Off
    --  Float arithmetic and math functions: no SPARK proof for them.
is

   type Polar_Result (Ok : Boolean := True) is record
      case Ok is
         when True =>
            Value : Ty.Polar;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The result of Polar: amplitude and phase, or an error.

   function Polar
     (Value : Ty.Complex; Variance : Ty.Complex_Variance) return Polar_Result;
   --  The amplitude and the phase of Value with their standard uncertainties,
   --  by the first derivative.
   --  Formula: amplitude a = hypot (re, im); phase = atan2 (im, re); with
   --  c = re / a and s = im / a, the variance along the value is
   --  c*c*vre + s*s*vim + 2*c*s*cov and across it s*s*vre + c*c*vim
   --  - 2*c*s*cov; the standard uncertainty of the phase is the root of the
   --  across variance divided by a.
   --  Units: the amplitude has the unit of Value, the phase is in radians
   --  from -pi to pi, the variances have the square of the unit of Value.
   --  Errors: Invalid_Input named "value" when Value is not finite, or when
   --  a*a is not above the largest variance in any direction (zero within its
   --  uncertainty); Invalid_Input named "variance" when a variance is
   --  negative or not finite, or the covariance is not finite.

end Ricemath_Nufft.Uncertainty;
