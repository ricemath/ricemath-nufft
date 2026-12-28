import Foundation
import XCTest
@testable import RiceMathNufft

/// Each function of the C header needs a call in the wrapper or a line in swift/not-in-this-package.tsv.
final class CoverageTests: XCTestCase {
    static func matches(_ pattern: String, in text: String) -> [String] {
        // The pattern has one group.
        guard let re = try? NSRegularExpression(pattern: pattern) else {
            return []
        }
        let range = NSRange(text.startIndex..., in: text)
        return re.matches(in: text, range: range).compactMap { m in
            Range(m.range(at: 1), in: text).map { String(text[$0]) }
        }
    }

    /// The names of the header that have no call and no exception line.
    static func uncovered(_ names: [String], source: String, exceptions: Set<String>) -> [String] {
        let code = source.split(separator: "\n").filter { !$0.trimmingCharacters(in: .whitespaces).hasPrefix("//") }
            .joined(separator: "\n")
        let called = Set(matches(#"\b(rm_nufft_\w+)\("#, in: code))
        return names.filter { !called.contains($0) && !exceptions.contains($0) }
    }

    static func header() throws -> [String] {
        let url = Fixtures.root.appendingPathComponent("capi/include/ricemath_nufft.h")
        let text = try String(contentsOf: url, encoding: .utf8)
        return matches(#"int32_t (rm_nufft_\w+)\("#, in: text)
    }

    static func wrapperSource() throws -> String {
        let dir = Fixtures.root.appendingPathComponent("swift/Sources/RiceMathNufft")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).filter { $0.hasSuffix(".swift") }.sorted()
        return try files.map { try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8) }.joined(separator: "\n")
    }

    static func exceptions() throws -> [String: String] {
        let url = Fixtures.root.appendingPathComponent("swift/not-in-this-package.tsv")
        let text = try String(contentsOf: url, encoding: .utf8)
        var out: [String: String] = [:]
        for line in text.split(separator: "\n") where !line.hasPrefix("#") && !line.trimmingCharacters(in: .whitespaces).isEmpty {
            let f = line.split(separator: "\t", maxSplits: 1, omittingEmptySubsequences: false).map(String.init)
            XCTAssertEqual(f.count, 2, "not-in-this-package.tsv: a line needs a function, a tab and a reason: \(line)")
            if f.count == 2 {
                XCTAssertFalse(f[1].trimmingCharacters(in: .whitespaces).isEmpty, "no reason for \(f[0])")
                out[f[0]] = f[1]
            }
        }
        return out
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try Self.header()
        XCTAssertFalse(names.isEmpty, "the header parse found no function")
        let ex = try Self.exceptions()
        let missing = Self.uncovered(names, source: try Self.wrapperSource(), exceptions: Set(ex.keys))
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in swift/not-in-this-package.tsv for: \(missing.joined(separator: ", "))")
        print("CoverageTests: \(names.count) header functions checked, \(ex.count) with a reason")
    }

    func testAMissingFunctionIsNamed() throws {
        let missing = Self.uncovered(["rm_nufft_nufft1", "rm_nufft_new_function"], source: "x = rm_nufft_nufft1(a)\n// rm_nufft_new_function(b)", exceptions: [])
        XCTAssertEqual(missing, ["rm_nufft_new_function"])
        let listed = Self.uncovered(["rm_nufft_new_function"], source: "", exceptions: ["rm_nufft_new_function"])
        XCTAssertTrue(listed.isEmpty)
    }

    /// Names the functions that no replay row covers. This is not a failure.
    func testReportFunctionsWithoutReplayData() throws {
        var replayed: Set<String> = ["nudft1_direct", "nudft2_direct", "polar", "nufft1_u", "nufft1_batch"]
        for base in ["nufft1", "nufft2"] {
            for suffix in ["", "_2d", "_3d"] {
                replayed.insert(base + suffix)
            }
        }
        for d in 1...3 {
            replayed.insert("nufft3_\(d)d")
        }
        var withoutData: [String] = []
        for name in try Self.header() {
            let core = String(name.dropFirst("rm_nufft_".count))
            let base = core.hasSuffix("_f32") ? String(core.dropLast(4)) : core
            let isScratch = base.contains("scratch_len")
            if !replayed.contains(base) && !isScratch {
                withoutData.append(name)
            }
        }
        for name in withoutData {
            print("NO REPLAY DATA: \(name): tests/fixtures/values.tsv has no row for this function")
        }
        print("ReplayTests: \(withoutData.count) functions have no replay data (listed above, not a failure)")
    }
}
