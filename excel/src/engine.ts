import type { Nufft } from "../../wasm/js/index.js";

/** The engine: `f64` holds the double-precision functions of the wasm wrapper. */
export interface Engine {
  readonly f64: Nufft;
}

/** The Excel error codes that the custom functions raise. */
export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: Engine | undefined;
let factory: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Install a loaded engine. */
export function setEngine(next: Engine): void {
  current = next;
}

/** The installed engine. Throws before `setEngine`. */
export function engine(): Engine {
  if (current === undefined) {
    throw new Error("the engine is not loaded: call setEngine first");
  }
  return current;
}

/** Install the error factory (part 3 passes `CustomFunctions.Error`). */
export function setErrorFactory(next: ErrorFactory): void {
  factory = next;
}

/** Build the error for an Excel error code. */
export function excelError(code: ExcelErrorCode, message: string): Error {
  return factory(code, message);
}

interface WrapperError {
  readonly name: string;
  readonly kind: string;
  readonly argument: string;
  readonly reason: string;
}

function isWrapperError(error: unknown): error is WrapperError {
  return (
    error instanceof Error &&
    error.name === "NufftError" &&
    "kind" in error &&
    typeof error.kind === "string" &&
    "argument" in error &&
    typeof error.argument === "string" &&
    "reason" in error &&
    typeof error.reason === "string"
  );
}

/** Run a wrapper call. Invalid input and no value give `#NUM!`, other kinds `#VALUE!`. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (!isWrapperError(error)) {
      throw error;
    }
    const message = `${error.argument}: ${error.reason}`;
    const numeric = error.kind === "InvalidInput" || error.kind === "NoValue";
    throw excelError(numeric ? "#NUM!" : "#VALUE!", message);
  }
}
