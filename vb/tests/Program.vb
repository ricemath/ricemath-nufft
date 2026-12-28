Imports System.Collections.Generic
Imports System.IO
Imports System.Linq
Imports System.Globalization
Imports System.Reflection
Imports RiceMath.Nufft

' Test program for the Visual Basic page. It calls the C# assembly from Visual Basic,
' one function of each form, and compares with the rows that the C# tests replay.
Module Program
    Private Structure Row
        Public Args As String()
        Public Value As Double()
        Public Scale As Double
    End Structure

    Private Function Num(s As String) As Double
        Return Double.Parse(s, CultureInfo.InvariantCulture)
    End Function

    Private Function Nums(text As String) As Double()
        If text.Length = 0 Then Return New Double() {}
        Return text.Split(","c).Select(AddressOf Num).ToArray()
    End Function

    Private Function Floats(v As Double()) As Single()
        Return v.Select(Function(x) CSng(x)).ToArray()
    End Function

    Private Function Widen(v As Single()) As Double()
        Return v.Select(Function(x) CDbl(x)).ToArray()
    End Function

    Private Function ToSign(text As String) As Sign
        Return If(text = "1", Sign.Plus, Sign.Minus)
    End Function

    Private Function Rows(fn As String) As List(Of Row)
        Dim path As String = If(Environment.GetEnvironmentVariable("RICEMATH_NUFFT_FIXTURES"), "tests/fixtures/values.tsv")
        Dim result As New List(Of Row)
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.StartsWith("function" & vbTab, StringComparison.Ordinal) Then Continue For
            Dim f As String() = line.Split(ControlChars.Tab)
            If f(0) = fn Then
                Dim r As Row
                r.Args = f(1).Split(";"c)
                r.Value = Nums(f(3))
                r.Scale = If(f(4).Length = 0, 1.0, Num(f(4)))
                result.Add(r)
            End If
        Next
        If result.Count = 0 Then Throw New InvalidOperationException("no fixture rows for " & fn)
        Return result
    End Function

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then Throw New InvalidOperationException(what)
    End Sub

    Private Sub Close(got As Double(), expected As Double(), tolerance As Double, what As String)
        Check(got.Length = expected.Length, what & ": length " & got.Length.ToString(CultureInfo.InvariantCulture))
        For i As Integer = 0 To got.Length - 1
            Check(Math.Abs(got(i) - expected(i)) <= tolerance, what & ": item " & i.ToString(CultureInfo.InvariantCulture) & " is " & got(i).ToString("R", CultureInfo.InvariantCulture))
        Next
    End Sub

    ' Numbers only (Double arrays).
    Private Function ReplayDouble() As String
        Dim n As Integer = 0
        For Each r As Row In Rows("type1_1d")
            Dim got As Double() = Transform.Nufft1(Nums(r.Args(2)), Nums(r.Args(3)), CLng(Num(r.Args(1))), ToSign(r.Args(0)), 1.0E-12)
            Close(got, r.Value, 10 * 1.0E-12 * r.Scale, "Nufft1 Double")
            n += 1
        Next
        Return "double ok: " & n.ToString(CultureInfo.InvariantCulture) & " rows"
    End Function

    ' Single precision.
    Private Function ReplaySingle() As String
        Dim n As Integer = 0
        For Each r As Row In Rows("type1_1d")
            Dim got As Single() = Transform.Nufft1(Floats(Nums(r.Args(2))), Floats(Nums(r.Args(3))), CLng(Num(r.Args(1))), ToSign(r.Args(0)), 1.0E-5F)
            Close(Widen(got), r.Value, 10 * 1.0E-5 * r.Scale, "Nufft1 Single")
            n += 1
        Next
        Return "single ok: " & n.ToString(CultureInfo.InvariantCulture) & " rows"
    End Function

    ' Array arguments: a shape array and point rows.
    Private Function ReplayShape() As String
        Dim n As Integer = 0
        For Each r As Row In Rows("type1_2d")
            Dim shape As Long() = Nums(r.Args(1)).Select(Function(x) CLng(x)).ToArray()
            Dim got As Double() = Transform.Nufft12D(Nums(r.Args(2)), Nums(r.Args(3)), shape, ToSign(r.Args(0)), 1.0E-12)
            Close(got, r.Value, 10 * 1.0E-12 * r.Scale, "Nufft12D")
            n += 1
        Next
        Return "shape ok: " & n.ToString(CultureInfo.InvariantCulture) & " rows"
    End Function

    ' Structure (record): Polar gives a PolarValue.
    Private Function ReplayPolar() As String
        Dim n As Integer = 0
        For Each r As Row In Rows("polar")
            Dim a As Double() = r.Args.Select(AddressOf Num).ToArray()
            Dim pv As PolarValue = Transform.Polar(a(0), a(1), a(2), a(3), a(4))
            Dim got As Double() = {pv.Amplitude, pv.AmplitudeStdDev, pv.Phase, pv.PhaseStdDev}
            For i As Integer = 0 To 3
                Check(Math.Abs(got(i) - r.Value(i)) <= 1.0E-14 * (1 + Math.Abs(r.Value(i))), "polar item " & i.ToString(CultureInfo.InvariantCulture))
            Next
            n += 1
        Next
        Return "polar ok: " & n.ToString(CultureInfo.InvariantCulture) & " rows"
    End Function

    ' Measured number with a standard deviation: WithVariance.
    Private Function ReplayVariance() As String
        Dim n As Integer = 0
        For Each r As Row In Rows("type1_1d_u")
            Dim m As Integer = CInt(Num(r.Args(0)))
            Dim res As WithVariance = Transform.Nufft1U(Nums(r.Args(1)), Nums(r.Args(2)), Nums(r.Args(3)), Nums(r.Args(4)), m, Sign.Plus, 1.0E-12)
            Check(res.Values.Length = 2 * m, "values length")
            Close(res.Variances, r.Value, 10 * 1.0E-12 * r.Scale, "Nufft1U")
            n += 1
        Next
        Return "variance ok: " & n.ToString(CultureInfo.InvariantCulture) & " rows"
    End Function

    ' A rejected input: the exception has the kind and the field.
    Private Function RejectedInput() As String
        Dim caught As NufftException = Nothing
        Try
            Transform.Nufft1({0.5}, {1.0, 0.0}, 4L, Sign.Minus, 1.0E-30)
        Catch e As NufftException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no exception")
        Check(caught.Kind = ErrorKind.InvalidInput AndAlso caught.Argument = "eps", "kind or argument: " & caught.Message)
        Return "error ok: " & caught.Kind.ToString() & " " & caught.Argument
    End Function

    ' Each function name on the page exists in the assembly.
    Private Function PageNames() As String
        Dim names As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Transform).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            names.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each line As String In File.ReadAllLines("vb/README.md")
            If line.StartsWith("**In Visual Basic:**", StringComparison.Ordinal) OrElse line.StartsWith("| `", StringComparison.Ordinal) Then
                Dim cell As String = line
                If line.StartsWith("| `", StringComparison.Ordinal) Then cell = line.Split("|"c)(1)
                For Each part As String In cell.Split("`"c).Where(Function(s, i) i Mod 2 = 1)
                    Dim name As String = part.Split("("c)(0).Trim()
                    If name.Length > 0 AndAlso Char.IsUpper(name(0)) Then
                        Check(names.Contains(name), "the page names " & name & ", the assembly has no such function")
                        count += 1
                    End If
                Next
            End If
        Next
        Check(count > 20, "too few function names on the page: " & count.ToString(CultureInfo.InvariantCulture))
        Return "page names ok: " & count.ToString(CultureInfo.InvariantCulture) & " names"
    End Function

    Function Main() As Integer
        Dim tests As New List(Of KeyValuePair(Of String, Func(Of String))) From {
            New KeyValuePair(Of String, Func(Of String))("double", AddressOf ReplayDouble),
            New KeyValuePair(Of String, Func(Of String))("single", AddressOf ReplaySingle),
            New KeyValuePair(Of String, Func(Of String))("shape", AddressOf ReplayShape),
            New KeyValuePair(Of String, Func(Of String))("polar", AddressOf ReplayPolar),
            New KeyValuePair(Of String, Func(Of String))("variance", AddressOf ReplayVariance),
            New KeyValuePair(Of String, Func(Of String))("error", AddressOf RejectedInput),
            New KeyValuePair(Of String, Func(Of String))("page", AddressOf PageNames)
        }
        Dim failed As Integer = 0
        For Each t As KeyValuePair(Of String, Func(Of String)) In tests
            Try
                Console.WriteLine(t.Value()())
            Catch e As Exception
                Console.WriteLine("FAIL {0}: {1}: {2}", t.Key, e.GetType().Name, e.Message)
                failed += 1
            End Try
        Next
        Return If(failed = 0, 0, 1)
    End Function
End Module
