import { createNufft } from "../../wasm/js/index.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import {
  nudft1Direct,
  nudft1DirectU,
  nudft2Direct,
  nufft1,
  nufft12d,
  nufft12dU,
  nufft13d,
  nufft13dU,
  nufft1Batch,
  nufft1BatchU,
  nufft1U,
  nufft2,
  nufft22d,
  nufft22dU,
  nufft23d,
  nufft23dU,
  nufft2Batch,
  nufft2BatchU,
  nufft2U,
  nufft3,
  nufft3ScratchLen,
  nufft3U,
  nufftGridScratchLen,
  nufftScratchLen,
  polar,
} from "./functions.ts";

/** The part of Office.js that this page uses. */
declare const Office: { onReady(callback?: () => void): Promise<unknown> };

/** The part of the custom functions runtime that this page uses. */
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

/** Every custom function id of `functions.json`, with the function that answers it. */
export const FUNCTION_MAP: Record<string, (...args: never[]) => unknown> = {
  POLAR: polar,
  NUDFT1_DIRECT: nudft1Direct,
  NUDFT1_DIRECT_U: nudft1DirectU,
  NUFFT_SCRATCH_LEN: nufftScratchLen,
  NUFFT1: nufft1,
  NUFFT2: nufft2,
  NUDFT2_DIRECT: nudft2Direct,
  NUFFT1_u: nufft1U,
  NUFFT2_u: nufft2U,
  NUFFT_GRID_SCRATCH_LEN: nufftGridScratchLen,
  NUFFT1_2D: nufft12d,
  NUFFT1_2D_u: nufft12dU,
  NUFFT2_2D: nufft22d,
  NUFFT2_2D_u: nufft22dU,
  NUFFT1_3D: nufft13d,
  NUFFT1_3D_u: nufft13dU,
  NUFFT2_3D: nufft23d,
  NUFFT2_3D_u: nufft23dU,
  NUFFT1_BATCH: nufft1Batch,
  NUFFT1_BATCH_u: nufft1BatchU,
  NUFFT2_BATCH: nufft2Batch,
  NUFFT2_BATCH_u: nufft2BatchU,
  NUFFT3_SCRATCH_LEN: nufft3ScratchLen,
  NUFFT3: nufft3,
  NUFFT3_u: nufft3U,
};

/** The wasm file, next to this page. */
const MODULE_URL = "./nufft.wasm";

function errorFor(code: ExcelErrorCode): string {
  const codes = CustomFunctions.ErrorCode;
  if (code === "#NUM!") return codes.invalidNumber;
  if (code === "#N/A") return codes.notAvailable;
  return codes.invalidValue;
}

/** Load the module, install the engine and the error factory, then associate every id. */
export async function register(): Promise<void> {
  await Office.onReady();
  const response = await fetch(MODULE_URL);
  setEngine({ f64: await createNufft(await response.arrayBuffer()) });
  setErrorFactory((code, message) => new CustomFunctions.Error(errorFor(code), message));
  for (const [id, fn] of Object.entries(FUNCTION_MAP)) {
    CustomFunctions.associate(id, fn);
  }
}

void register();
