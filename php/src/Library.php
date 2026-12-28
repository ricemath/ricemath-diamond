<?php

declare(strict_types=1);

namespace RiceMath\Diamond;

/**
 * Loads the C library and calls its functions. Not for direct use: call the methods of Diamond.
 *
 * An argument is a pair [kind, value] or a triple [kind, value, name]:
 * n = size_t, r = real number, u = uint32, R = real array, C = complex array (flat re, im pairs);
 * outputs: oS = one real, oU = one uint32, oB = bounds, oR = real array of a length,
 * oC = complex array of a length (the value is the length).
 */
final class Library
{
    private const MAX_OUTPUT = 1 << 20;
    private static ?\FFI $ffi = null;

    /** Return the name of the library file for this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_diamond_capi.dylib',
            'Windows' => 'ricemath_diamond_capi.dll',
            default => 'libricemath_diamond_capi.so',
        };
    }

    /** Return the FFI object. Load the library on the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new DiamondException(ErrorKind::LoadFailed, '', 'the PHP extension ffi is not loaded');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new DiamondException(ErrorKind::LoadFailed, '', 'cannot read declarations.h');
        }
        $candidates = [];
        $env = getenv('RICEMATH_DIAMOND_LIB');
        if ($env !== false && $env !== '') {
            $candidates['RICEMATH_DIAMOND_LIB'] = $env;
        }
        $candidates['php/lib'] = dirname(__DIR__) . '/lib/' . self::fileName();
        $candidates['system search'] = self::fileName();
        $tried = [];
        foreach ($candidates as $where => $path) {
            if ($where !== 'system search' && !is_file($path)) {
                $tried[] = "$where ($path): no such file";
                continue;
            }
            try {
                self::$ffi = \FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (\FFI\Exception $e) {
                $tried[] = "$where ($path): " . $e->getMessage();
            }
        }
        throw new DiamondException(
            ErrorKind::LoadFailed,
            '',
            'the C library was not loaded; tried: ' . implode('; ', $tried),
        );
    }

    /** Return the number of elements, or throw when it is too large to allocate. */
    public static function size(int $count, string $field): int
    {
        if ($count < 0 || $count > self::MAX_OUTPUT) {
            throw new DiamondException(ErrorKind::InvalidInput, $field, 'the size is out of range');
        }
        return $count;
    }

    /**
     * Call one C function and return the list of its outputs.
     *
     * @param list<array<mixed>> $args
     * @return list<mixed>
     */
    public static function call(string $name, bool $single, array $args): array
    {
        $ffi = self::ffi();
        $real = $single ? 'float' : 'double';
        $cplx = $single ? 'rm_diamond_complex_f32' : 'rm_diamond_complex';
        $c = [];
        $outs = [];
        foreach ($args as $arg) {
            $kind = $arg[0];
            $value = $arg[1] ?? 0;
            $field = $arg[2] ?? '';
            switch ($kind) {
                case 'n':
                    $c[] = self::size($value, $field);
                    break;
                case 'u':
                    if ($value < 0 || $value > 4294967295) {
                        throw new DiamondException(ErrorKind::InvalidInput, $field, 'not a uint32');
                    }
                    $c[] = $value;
                    break;
                case 'r':
                    $c[] = (float) $value;
                    break;
                case 'R':
                    $c[] = self::realArray($ffi, $real, $value);
                    $c[] = count($value);
                    break;
                case 'C':
                    if (count($value) % 2 !== 0) {
                        throw new DiamondException(ErrorKind::InvalidInput, $field, 'the length is odd');
                    }
                    $c[] = self::complexArray($ffi, $cplx, $value);
                    $c[] = intdiv(count($value), 2);
                    break;
                case 'oS':
                    $buf = $ffi->new("{$real}[1]");
                    $c[] = $buf;
                    $outs[] = ['S', $buf, 1];
                    break;
                case 'oU':
                    $buf = $ffi->new('uint32_t[1]');
                    $c[] = $buf;
                    $outs[] = ['U', $buf, 1];
                    break;
                case 'oB':
                    $buf = $ffi->new($single ? 'rm_diamond_bounds_f32' : 'rm_diamond_bounds');
                    $c[] = \FFI::addr($buf);
                    $outs[] = ['B', $buf, 1];
                    break;
                case 'oR':
                    $n = self::size($value, $field);
                    $buf = $ffi->new("{$real}[" . max(1, $n) . ']');
                    $c[] = $buf;
                    $c[] = $n;
                    $outs[] = ['R', $buf, $n];
                    break;
                case 'oC':
                    $n = self::size($value, $field);
                    $buf = $ffi->new("{$cplx}[" . max(1, $n) . ']');
                    $c[] = $buf;
                    $c[] = $n;
                    $outs[] = ['C', $buf, $n];
                    break;
                default:
                    throw new \LogicException("unknown argument kind $kind");
            }
        }
        $detail = $ffi->new('rm_diamond_error_detail');
        $c[] = \FFI::addr($detail);
        $function = 'rm_diamond_' . $name . ($single ? '_f32' : '');
        $status = $ffi->$function(...$c);
        if ($status !== 0) {
            throw self::exception($status, $detail);
        }
        return array_map(self::read(...), $outs);
    }

    /** Make the exception of a C status code and its detail. */
    private static function exception(int $status, \FFI\CData $detail): DiamondException
    {
        $kind = ErrorKind::tryFrom($status & 255);
        if ($kind === null || $kind === ErrorKind::LoadFailed) {
            $kind = ErrorKind::UnknownError;
        }
        $set = $detail->set;
        return new DiamondException(
            $kind,
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            $status,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }

    /**
     * Read one output buffer.
     *
     * @param array{0: string, 1: \FFI\CData, 2: int} $out
     */
    private static function read(array $out): mixed
    {
        [$kind, $buf, $n] = $out;
        switch ($kind) {
            case 'S':
                return (float) $buf[0];
            case 'U':
                return (int) $buf[0];
            case 'B':
                return new Bounds((float) $buf->lower, (float) $buf->upper);
            case 'R':
                $list = [];
                for ($i = 0; $i < $n; $i++) {
                    $list[] = (float) $buf[$i];
                }
                return $list;
            default:
                $list = [];
                for ($i = 0; $i < $n; $i++) {
                    $list[] = (float) $buf[$i]->re;
                    $list[] = (float) $buf[$i]->im;
                }
                return $list;
        }
    }

    /**
     * Copy a PHP list of numbers into a C array.
     *
     * @param array<mixed> $values
     */
    private static function realArray(\FFI $ffi, string $type, array $values): \FFI\CData
    {
        $buf = $ffi->new("{$type}[" . max(1, count($values)) . ']');
        $i = 0;
        foreach ($values as $v) {
            $buf[$i++] = (float) $v;
        }
        return $buf;
    }

    /**
     * Copy a flat PHP list re, im, re, im into a C array of complex numbers.
     *
     * @param array<mixed> $values
     */
    private static function complexArray(\FFI $ffi, string $type, array $values): \FFI\CData
    {
        $buf = $ffi->new("{$type}[" . max(1, intdiv(count($values), 2)) . ']');
        $i = 0;
        foreach (array_values($values) as $k => $v) {
            if ($k % 2 === 0) {
                $buf[$i]->re = (float) $v;
            } else {
                $buf[$i++]->im = (float) $v;
            }
        }
        return $buf;
    }
}
