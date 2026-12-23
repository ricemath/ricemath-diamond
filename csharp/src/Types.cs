namespace RiceMath.Diamond;

/// <summary>The lower and the upper bound of a diamond norm, in double form.</summary>
/// <param name="Lower">The lower bound.</param>
/// <param name="Upper">The upper bound.</param>
public readonly record struct Bounds(double Lower, double Upper);

/// <summary>The lower and the upper bound of a diamond norm, in float form.</summary>
/// <param name="Lower">The lower bound.</param>
/// <param name="Upper">The upper bound.</param>
public readonly record struct BoundsF32(float Lower, float Upper);

/// <summary>Eigenvalues and eigenvectors of a Hermitian matrix, in double form.</summary>
/// <param name="Values">The eigenvalues, smallest first.</param>
/// <param name="Vectors">The eigenvectors as pairs re, im in row-major order.</param>
public readonly record struct Eigen(double[] Values, double[] Vectors);

/// <summary>Eigenvalues and eigenvectors of a Hermitian matrix, in float form.</summary>
/// <param name="Values">The eigenvalues, smallest first.</param>
/// <param name="Vectors">The eigenvectors as pairs re, im in row-major order.</param>
public readonly record struct EigenF32(float[] Values, float[] Vectors);

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid.</summary>
    InvalidInput = 1,

    /// <summary>The value does not exist for this input.</summary>
    NoValue = 2,

    /// <summary>An argument was null.</summary>
    NullPointer = 3,

    /// <summary>The C library stopped with a panic.</summary>
    Panic = 4,

    /// <summary>Any other error.</summary>
    UnknownError = 5,
}
