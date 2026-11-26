const writeRetryDelays = [150, 350, 650];
const readbackDelays = [250, 450, 750, 1200];
const delay = (milliseconds: number) => new Promise<void>(resolve => setTimeout(resolve, milliseconds));

export async function confirmPower<T extends { on: boolean | null }>({
  requested, write, read, isBusy, acknowledged, wait = delay,
}: {
  requested: boolean;
  write: () => Promise<unknown>;
  read: (signal: AbortSignal) => Promise<T | undefined>;
  isBusy: (error: unknown) => boolean;
  acknowledged: () => void;
  wait?: (milliseconds: number) => Promise<void>;
}) {
  for (let attempt = 0; ; attempt++) {
    try {
      await write();
      break;
    } catch (error) {
      const retryDelay = writeRetryDelays[attempt];
      if (retryDelay === undefined || !isBusy(error)) throw error;
      await wait(retryDelay);
    }
  }
  acknowledged();

  const signal = AbortSignal.timeout(5000);
  let last: T | undefined;
  for (const retryDelay of readbackDelays) {
    await wait(retryDelay);
    if (signal.aborted) break;
    try {
      const observed = await read(signal);
      if (observed?.on === requested) return { confirmed: true, observed };
      if (observed && observed.on !== null) last = observed;
    } catch {
      if (signal.aborted) break;
    }
  }
  return { confirmed: false, observed: last };
}
