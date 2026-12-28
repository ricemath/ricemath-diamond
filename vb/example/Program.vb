Imports System
Imports RiceMath.Diamond

Module Example
    Sub Main()
        Dim a() As Double = {3, 0, 0, 0, 0, 0, -4, 0}
        Console.WriteLine(Diamond.TraceNorm(2, a).ToString("F6"))
        Try
            Diamond.TraceNorm(17, New Double(1) {})
        Catch e As DiamondException
            Console.WriteLine(e.Kind.ToString() & " " & e.Field)
        End Try
    End Sub
End Module
