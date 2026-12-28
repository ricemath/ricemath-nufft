import CRiceMathNufft

/// The kind of an error that the C library reports.
public enum NufftErrorKind: Int32, Sendable {
    case invalidInput = 1
    case length = 2
    case overflow = 3
    case nullPointer = 4
    case internalError = 5
}

/// An error of the library. A bad input throws this error; the process does not stop.
public struct NufftError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: NufftErrorKind
    /// The name of the argument that caused the error.
    public let argument: String
    /// A short reason.
    public let reason: String
    /// The size that the library expected (for a length error).
    public let expected: UInt64
    /// The size that the library found (for a length error).
    public let found: UInt64

    public init(kind: NufftErrorKind, argument: String, reason: String, expected: UInt64 = 0, found: UInt64 = 0) {
        self.kind = kind
        self.argument = argument
        self.reason = reason
        self.expected = expected
        self.found = found
    }

    public var description: String {
        "\(kind) \(argument): \(reason)"
    }
}

/// The sign of the exponent.
public enum Sign: Int32, Sendable {
    case minus = 0
    case plus = 1
}

/// The order of the modes in a batch result.
public enum ModeOrder: Int32, Sendable {
    /// From the most negative mode upward.
    case rising = 0
    /// Mode 0 first, the negative modes last.
    case fft = 1
}

/// A result with its variances. `values` holds complex pairs (re, im).
/// `variances` holds triples (variance of re, variance of im, covariance).
public struct WithVariance<T: Sendable>: Sendable {
    public let values: [T]
    public let variances: [T]
}

/// Amplitude and phase, each with its standard deviation. The phase is in radians.
public struct PolarValue<T: Sendable>: Sendable {
    public let amplitude: T
    public let amplitudeStdDev: T
    public let phase: T
    public let phaseStdDev: T
}

private func text<S>(_ chars: S) -> String {
    withUnsafeBytes(of: chars) { raw in
        String(decoding: raw.prefix(while: { $0 != 0 }), as: UTF8.self)
    }
}

func check(_ status: Int32, _ err: rm_nufft_error) throws {
    if status == 0 {
        return
    }
    let code = err.kind != 0 ? err.kind : status
    throw NufftError(
        kind: NufftErrorKind(rawValue: code) ?? .internalError,
        argument: text(err.name),
        reason: text(err.reason),
        expected: err.expected,
        found: err.found
    )
}

func pairs<T>(_ values: [T], _ name: String) throws -> Int {
    if values.count % 2 != 0 {
        throw NufftError(kind: .length, argument: name, reason: "complex array has an odd length",
                         expected: UInt64(values.count + 1), found: UInt64(values.count))
    }
    return values.count / 2
}

func rows<T>(_ values: [T], _ width: Int, _ name: String) throws -> Int {
    if values.count % width != 0 {
        throw NufftError(kind: .length, argument: name, reason: "length is not a multiple of \(width)",
                         expected: UInt64((values.count / width + 1) * width), found: UInt64(values.count))
    }
    return values.count / width
}

func mul(_ a: Int, _ b: Int, _ name: String) throws -> Int {
    if a < 0 || b < 0 {
        throw NufftError(kind: .invalidInput, argument: name, reason: "must not be negative")
    }
    let (r, over) = a.multipliedReportingOverflow(by: b)
    if over || r > (1 << 32) {
        throw NufftError(kind: .overflow, argument: name, reason: "size is too large")
    }
    return r
}

func cells(_ shape: [Int], _ dims: Int) throws -> Int {
    if shape.count != dims {
        throw NufftError(kind: .length, argument: "shape", reason: "shape needs \(dims) values",
                         expected: UInt64(dims), found: UInt64(shape.count))
    }
    var n = 1
    for s in shape {
        n = try mul(n, s, "shape")
    }
    return n
}

/// Memory for one call. Free it with `free()` after the call.
final class Arena {
    private var blocks: [UnsafeMutableRawPointer] = []

    func copy<T>(_ values: [T]) -> UnsafeMutableRawPointer {
        let p = UnsafeMutablePointer<T>.allocate(capacity: max(values.count, 1))
        p.initialize(from: values, count: values.count)
        let raw = UnsafeMutableRawPointer(p)
        blocks.append(raw)
        return raw
    }

    func zeros(_ count: Int, _ stride: Int) throws -> UnsafeMutableRawPointer {
        let bytes = try mul(max(count, 1), stride, "memory")
        let raw = UnsafeMutableRawPointer.allocate(byteCount: bytes, alignment: 16)
        raw.initializeMemory(as: UInt8.self, repeating: 0, count: bytes)
        blocks.append(raw)
        return raw
    }

    func read<T>(_ raw: UnsafeMutableRawPointer, _ count: Int, _ type: T.Type) -> [T] {
        Array(UnsafeBufferPointer(start: raw.assumingMemoryBound(to: T.self), count: count))
    }

    func free() {
        for b in blocks {
            b.deallocate()
        }
        blocks.removeAll()
    }
}

extension Nufft {
    /// Amplitude and phase of a complex value with its variance. Calls `rm_nufft_polar`.
    public static func polar(re: Double, im: Double, varRe: Double, varIm: Double, covariance: Double) throws -> PolarValue<Double> {
        var out = rm_nufft_polar_value()
        var err = rm_nufft_error()
        let status = rm_nufft_polar(
            rm_nufft_complex(re: re, im: im),
            rm_nufft_complex_variance(re: varRe, im: varIm, covariance: covariance), &out, &err)
        try check(status, err)
        return PolarValue(amplitude: out.amplitude, amplitudeStdDev: out.amplitude_std_dev,
                          phase: out.phase, phaseStdDev: out.phase_std_dev)
    }

    /// Amplitude and phase of a complex value with its variance, single precision. Calls `rm_nufft_polar_f32`.
    public static func polar(re: Float, im: Float, varRe: Float, varIm: Float, covariance: Float) throws -> PolarValue<Float> {
        var out = rm_nufft_polar_value_f32()
        var err = rm_nufft_error()
        let status = rm_nufft_polar_f32(
            rm_nufft_complex_f32(re: re, im: im),
            rm_nufft_complex_variance_f32(re: varRe, im: varIm, covariance: covariance), &out, &err)
        try check(status, err)
        return PolarValue(amplitude: out.amplitude, amplitudeStdDev: out.amplitude_std_dev,
                          phase: out.phase, phaseStdDev: out.phase_std_dev)
    }
}
