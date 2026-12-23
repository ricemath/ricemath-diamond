using System;

namespace RiceMath.Diamond;

/// <summary>The error of a call of the C library.</summary>
public sealed class DiamondException : Exception
{
    internal DiamondException(string message, ErrorKind kind, int parameterPosition, string field, string reason,
        ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(message)
    {
        Kind = kind;
        ParameterPosition = parameterPosition;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the parameter that caused the error, or -1 when none did.</summary>
    public int ParameterPosition { get; }

    /// <summary>Gets the name of the field that caused the error; it can be empty.</summary>
    public string Field { get; }

    /// <summary>Gets the reason that the C library gives; it can be empty.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count or size, when the C library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the count or size that was found, when the C library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index of the entry that caused the error, when the C library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected number, when the C library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the number that was found, when the C library gives one.</summary>
    public double? FoundValue { get; }

    internal static unsafe DiamondException From(int code, ErrorDetail* d)
    {
        int kindNumber = Native.ErrorKind(code);
        var kind = Enum.IsDefined(typeof(ErrorKind), kindNumber) ? (ErrorKind)kindNumber : ErrorKind.UnknownError;
        string name = Native.Text(Native.ErrorKindName(code));
        int position = code >= 256 ? (code / 256) - 1 : -1;
        string field = Native.Fixed(d->Field, 32);
        string reason = Native.Fixed(d->Reason, 128);
        uint set = d->Set;
        string message = name + (field.Length > 0 ? " (" + field + ")" : string.Empty)
            + (reason.Length > 0 ? ": " + reason : string.Empty);
        return new DiamondException(
            message,
            kind,
            position,
            field,
            reason,
            (set & 1) != 0 ? d->Expected : null,
            (set & 2) != 0 ? d->Found : null,
            (set & 4) != 0 ? d->Index : null,
            (set & 8) != 0 ? d->ExpectedValue : null,
            (set & 16) != 0 ? d->FoundValue : null);
    }
}
