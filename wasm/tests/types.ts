import { createNufft, NufftError, type UncertainResult, type Values, type Options, type Result } from '../js/index.js';
async function example(bytes: Uint8Array<ArrayBuffer>) {
  const api = await createNufft(bytes);
  const plain: Values = api.nufft1([0], [1, 0], 3);
  const uncertain: UncertainResult = api.nufft1(new Float64Array([0]), [1, 0], 3, { stdDev: 0.1 });
  const grid: UncertainResult = api.nufft12d([0, 0], [1, 0], [2, 2], { stdDev: [0.1, 0.2] });
  const three: UncertainResult = api.nufft3([0], [1, 0], [0], 1, { pointStdDev: 0 });
  const dynamicOptions: Options = Math.random() > 0.5 ? { stdDev: 0 } : {};
  const dynamic: Result = api.nufft1([0], [1, 0], 3, dynamicOptions);
  const f32: Float32Array = api.nufft1F32([0], [1, 0], 3, { eps: 0.01 });
  const ratio: UncertainResult = api.nufft1Ratio([0n], [1n, { num: 0n, den: 1n }], 3,
    { eps: { num: 1n, den: 100n }, stdDev: 0n });
  const exact: { num: bigint; den: bigint } = api.nufftScratchLenRatio(3,
    { eps: { num: 1n, den: 100n } });
  const singleLength: number = api.nufftScratchLenF32(3);
  const length: bigint = api.nufftScratchLen(3);
  const plan = api.plan1(3);
  plan.setPoints([0]);
  const result: UncertainResult = plan.execute1([1, 0], { stdDev: 0 });
  return { f32, ratio, exact, singleLength, dynamic, plain, uncertain, grid, three, length, result, error: new NufftError('Length', 'strengths', 'wrong length') };
}
void example;
