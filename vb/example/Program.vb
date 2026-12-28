Imports System.Globalization
Imports RiceMath.Nufft

Module Example
    ' Six decimals. The sum with 0.0 turns -0.0 into 0.0.
    Private Function Show(x As Double) As String
        Return (Math.Round(x, 6) + 0.0).ToString("F6", CultureInfo.InvariantCulture)
    End Function

    Sub Main()
        Dim points As Double() = {0.0, Math.PI / 2.0}
        Dim strengths As Double() = {1.0, 0.0, 0.0, 1.0} ' 1 and i
        Dim modes As Double() = Transform.Nufft1(points, strengths, 3L, Sign.Plus, 1.0E-9)
        For k As Integer = 0 To 2
            Console.WriteLine("mode {0}: {1} {2}", k - 1, Show(modes(2 * k)), Show(modes(2 * k + 1)))
        Next
        Try
            Transform.Nufft1(points, strengths, 3L, Sign.Plus, 5.0)
        Catch e As NufftException
            Console.WriteLine("{0} {1}: {2}", e.Kind, e.Argument, e.Reason)
        End Try
    End Sub
End Module
