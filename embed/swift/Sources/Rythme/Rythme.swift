import CRythme
import Foundation

/// A Rythme program inside an application.
///
///     let program = try Rythme("fn hello(name) = \"Hello {name}!\"")
///     let text: String = try program.call("hello", "Ada")
///
/// Values travel as JSON: whatever is `Encodable` goes to the program, whatever is `Decodable`
/// comes back (a record is a `struct`, `None` an optional without a value).
///
/// A program has a thread of its own. Any thread may call it; the calls run one after the other,
/// and wait for their answer. From a view, `await` the `async` form of `call`.
public final class Rythme: @unchecked Sendable {
    /// What the application asks of a program.
    public struct Options: Encodable, Sendable {
        /// The name of the file, in the messages.
        public var name: String?
        /// The folder where `use` finds the other files (`Bundle.main.resourcePath`).
        public var folder: String?
        /// Of the messages: `en`, `fr`, `es`, `de`, `pt`, `zh`, `it` or `ja`.
        public var language: String?
        /// May the program read and write files, and use the network?
        public var files: Bool?
        /// The most function calls for one answer: then the program stops with an error.
        public var calls: Int?
        /// `random` and `shuffle` always draw the same.
        public var seed: Int?

        public init(
            name: String? = nil, folder: String? = nil, language: String? = nil, files: Bool? = nil, calls: Int? = nil,
            seed: Int? = nil
        ) {
            self.name = name
            self.folder = folder
            self.language = language
            self.files = files
            self.calls = calls
            self.seed = seed
        }
    }

    /// An error of the program, as `rythme` shows it.
    public struct Problem: Error, Decodable, CustomStringConvertible, LocalizedError, Sendable {
        public let code: String?
        public let message: String
        /// The whole message, with the line of the program.
        public let text: String
        public let line: Int?
        public let column: Int?

        public var description: String { text }
        public var errorDescription: String? { message }
    }

    /// What the function gave, and what it printed.
    public struct Answer<Value> {
        public let value: Value
        public let output: String
    }

    /// What the lines of the program printed.
    public let output: String
    public let warnings: [Problem]
    private let program: OpaquePointer

    /// Checks a program and runs its lines.
    public init(_ source: String, options: Options = Options()) throws {
        let options = String(decoding: try JSONEncoder().encode(options), as: UTF8.self)
        var answer: UnsafeMutablePointer<CChar>?
        let program = rythme_open(source, options, &answer)
        let started: Started
        do {
            started = try Rythme.read(answer)
        } catch {
            rythme_close(program)
            throw error
        }
        guard let program, started.error == nil else {
            throw started.error ?? Problem(code: nil, message: "no answer", text: "no answer", line: nil, column: nil)
        }
        self.program = program
        output = started.output
        warnings = started.warnings ?? []
    }

    deinit {
        rythme_close(program)
    }

    /// Calls a function of the program, and says what it printed too.
    ///
    /// `arguments`: a JSON array.
    public func answer<Value: Decodable>(_ function: String, json arguments: String, as: Value.Type = Value.self) throws -> Answer<Value> {
        let whole: Called<Value> = try Rythme.read(rythme_call(program, function, arguments))
        if let error = whole.error {
            throw error
        }
        return Answer(value: whole.value!, output: whole.output)
    }

    /// Calls a function of the program.
    public func call<Value: Decodable>(_ function: String, _ arguments: any Encodable...) throws -> Value {
        try answer(function, json: Rythme.json(arguments)).value
    }

    /// The same, for what it prints or changes on the screen only.
    public func run(_ function: String, _ arguments: any Encodable...) throws -> String {
        try answer(function, json: Rythme.json(arguments), as: Anything.self).output
    }

    /// The same, without keeping the thread that asks.
    public func call<Value: Decodable & Sendable>(_ function: String, _ arguments: any Encodable...) async throws -> Value {
        let arguments = try Rythme.json(arguments)
        return try await withCheckedThrowingContinuation { done in
            DispatchQueue.global().async {
                done.resume(with: Result { try self.answer(function, json: arguments).value })
            }
        }
    }

    private struct Started: Decodable {
        let output: String
        let error: Problem?
        let warnings: [Problem]?
    }

    private struct Called<Value: Decodable>: Decodable {
        enum Keys: CodingKey { case value, output, error }

        let value: Value?
        let output: String
        let error: Problem?

        init(from decoder: any Decoder) throws {
            let fields = try decoder.container(keyedBy: Keys.self)
            output = try fields.decode(String.self, forKey: .output)
            error = try fields.decodeIfPresent(Problem.self, forKey: .error)
            // (Here, and not above: null is a value, for an optional.)
            value = error == nil ? try fields.decode(Value.self, forKey: .value) : nil
        }
    }

    /// Reads any value, and forgets it.
    private struct Anything: Decodable {
        init(from decoder: any Decoder) throws {}
    }

    private static func json(_ arguments: [any Encodable]) throws -> String {
        let each = try arguments.map { String(decoding: try JSONEncoder().encode($0), as: UTF8.self) }
        return "[" + each.joined(separator: ",") + "]"
    }

    private static func read<Whole: Decodable>(_ answer: UnsafeMutablePointer<CChar>?) throws -> Whole {
        defer { rythme_free(answer) }
        guard let answer else {
            throw Problem(code: nil, message: "no answer", text: "no answer", line: nil, column: nil)
        }
        let bytes = Data(bytesNoCopy: answer, count: strlen(answer), deallocator: .none)
        return try JSONDecoder().decode(Whole.self, from: bytes)
    }
}
