Imports System
Imports System.Collections.Generic
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports RiceMath.Diamond

' A plain test program: the exit code is not zero when one check fails.
Module Tests
    Private failures As Integer = 0
    Private root As String = "."

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then
            failures += 1
            Console.Error.WriteLine("FAIL: " & message)
        End If
    End Sub

    Function Main(args() As String) As Integer
        If args.Length > 0 Then root = args(0)
        If args.Length > 1 Then Environment.SetEnvironmentVariable("RICEMATH_DIAMOND_LIB", args(1))
        PageNames()
        Errors()
        Forms()
        Console.WriteLine(If(failures = 0, "vb tests: ok", "vb tests: " & failures & " failures"))
        Return If(failures = 0, 0, 1)
    End Function

    Private Function Number(text As String) As Double
        Select Case text.ToLowerInvariant()
            Case "nan" : Return Double.NaN
            Case "inf", "+inf", "infinity" : Return Double.PositiveInfinity
            Case "-inf", "-infinity" : Return Double.NegativeInfinity
            Case Else : Return Double.Parse(text, CultureInfo.InvariantCulture)
        End Select
    End Function

    Private Function Numbers(field As String) As Double()
        If field = "-" Then Return New Double() {}
        Return field.Split(";"c).Select(AddressOf Number).ToArray()
    End Function

    Private Function MaxDiff(a() As Double, b() As Double) As Double
        If a.Length <> b.Length Then Return Double.PositiveInfinity
        Dim m As Double = 0
        For k As Integer = 0 To a.Length - 1
            m = Math.Max(m, Math.Abs(a(k) - b(k)))
        Next
        Return m
    End Function

    Private Function Widen(a() As Single) As Double()
        Return a.Select(Function(x) CDbl(x)).ToArray()
    End Function

    ' Every function name on the page is a method of the assembly.
    Private Sub PageNames()
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb/README.md"))
        Dim methods As New HashSet(Of String)(
            GetType(Diamond).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim count As Integer = 0
        For Each m As System.Text.RegularExpressions.Match In System.Text.RegularExpressions.Regex.Matches(
                page, "^### (\w+)\s*$", System.Text.RegularExpressions.RegexOptions.Multiline)
            count += 1
            Check(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such method")
        Next
        Check(count > 40, "too few function sections on the page: " & count)
    End Sub

    ' A rejected input throws an exception with the kind and the field.
    Private Sub Errors()
        Try
            Diamond.TraceNorm(2, New Double(3) {})
            Check(False, "TraceNorm with a wrong length did not throw")
        Catch e As DiamondException
            Check(e.Kind = ErrorKind.InvalidInput, "kind of a wrong length: " & e.Kind.ToString())
            Check(e.Field.Length > 0 AndAlso e.Reason.Length > 0, "empty detail: " & e.Message)
        End Try
        Try
            Diamond.DepolarizingDiamond(2, Double.NaN, 0.5)
            Check(False, "NaN probability did not throw")
        Catch e As DiamondException
            Check(e.Kind = ErrorKind.InvalidInput, "kind of NaN: " & e.Kind.ToString())
        End Try
        Check(Diamond.Version.Length > 0, "empty version")
    End Sub

    ' One function of each form, compared with the data that the C# tests replay.
    Private Sub Forms()
        Dim rows As New Dictionary(Of String, String())
        Dim want As New HashSet(Of String)(New String() {
            "trace_norm", "helstrom_success", "hermitian_eigenvalues", "diamond_bounds", "hermitian_eigen"})
        Dim f32rows As New Dictionary(Of String, String())
        For Each f32 As Boolean In New Boolean() {False, True}
            Dim file As String = If(f32, "values_f32.tsv", "values.tsv")
            Dim lines = File.ReadAllLines(Path.Combine(root, "tests/fixtures", file)).
                Where(Function(l) l.Length > 0 AndAlso Not l.StartsWith("#"c)).ToList()
            Dim header = lines(0).Split(ChrW(9)).ToList()
            Dim eps As Double = If(f32, Math.Pow(2, -23), Math.Pow(2, -52))
            Dim seen As New HashSet(Of String)
            For Each line In lines.Skip(1)
                Dim r = line.Split(ChrW(9))
                Dim fn = r(header.IndexOf("function"))
                If Not want.Contains(fn) OrElse r(header.IndexOf("error")) <> "-" Then Continue For
                Dim args = Numbers(r(header.IndexOf("args")))
                Dim ints = Numbers(r(header.IndexOf("ints"))).Select(Function(d) CInt(d)).ToArray()
                Dim o = Numbers(r(header.IndexOf("o")))
                Dim bound As Double = Number(r(header.IndexOf("k"))) * eps * Number(r(header.IndexOf("scale")))
                Dim y As Double() = If(f32, Run32(fn, ints, args.Select(Function(d) CSng(d)).ToArray()), Run64(fn, ints, args))
                Check(MaxDiff(y, o) <= bound, file & " " & fn & ": error " & MaxDiff(y, o) & " bound " & bound)
                seen.Add(fn)
            Next
            Check(seen.Count = want.Count, file & ": forms not replayed: " & (want.Count - seen.Count))
            Console.WriteLine(file & ": " & seen.Count & " forms replayed")
        Next
    End Sub

    Private Function Cut(Of T)(a() As T, from As Integer, upto As Integer) As T()
        Dim lo As Integer = Math.Min(from, a.Length)
        Dim hi As Integer = Math.Min(upto, a.Length)
        Return a.Skip(lo).Take(hi - lo).ToArray()
    End Function

    Private Function Run64(fn As String, i() As Integer, a() As Double) As Double()
        Dim hn As Integer = If(i.Length > 0, 1 + 2 * i(0) * i(0), 0)
        Select Case fn
            Case "trace_norm" : Return New Double() {Diamond.TraceNorm(i(0), a)}
            Case "helstrom_success" : Return New Double() {Diamond.HelstromSuccess(i(0), a(0), Cut(a, 1, hn), Cut(a, hn, a.Length))}
            Case "hermitian_eigenvalues" : Return Diamond.HermitianEigenvalues(i(0), a)
            Case "hermitian_eigen" : Return Diamond.HermitianEigen(i(0), a).Values
            Case "diamond_bounds"
                Dim b As Bounds = Diamond.DiamondBounds(i(0), i(1), a)
                Return New Double() {b.Lower, b.Upper}
            Case Else : Throw New InvalidOperationException("no call for " & fn)
        End Select
    End Function

    Private Function Run32(fn As String, i() As Integer, a() As Single) As Double()
        Dim hn As Integer = If(i.Length > 0, 1 + 2 * i(0) * i(0), 0)
        Select Case fn
            Case "trace_norm" : Return New Double() {Diamond.TraceNorm(i(0), a)}
            Case "helstrom_success" : Return New Double() {Diamond.HelstromSuccess(i(0), a(0), Cut(a, 1, hn), Cut(a, hn, a.Length))}
            Case "hermitian_eigenvalues" : Return Widen(Diamond.HermitianEigenvalues(i(0), a))
            Case "hermitian_eigen" : Return Widen(Diamond.HermitianEigen(i(0), a).Values)
            Case "diamond_bounds"
                Dim b As BoundsF32 = Diamond.DiamondBounds(i(0), i(1), a)
                Return New Double() {b.Lower, b.Upper}
            Case Else : Throw New InvalidOperationException("no call for " & fn)
        End Select
    End Function
End Module
