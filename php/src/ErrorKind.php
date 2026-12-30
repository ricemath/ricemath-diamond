<?php

declare(strict_types=1);

namespace RiceMath\Diamond;

/** The kind of an error. The first five kinds come from the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    /** The C library file was not found or not loaded. */
    case LoadFailed = 6;
}
