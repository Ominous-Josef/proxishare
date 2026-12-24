/**
 * Column layout of the history table at 880px and wider, shared by the
 * header row (TransfersView) and each TransferRow so they line up.
 * Kept as whole class strings so Tailwind finds them.
 *
 * Columns: icon | Name | (Device) | Size | Status | When | expand
 */
export const transferColumns = (showDevice: boolean): string =>
  showDevice
    ? "@min-[880px]:grid-cols-[2rem_minmax(0,1fr)_minmax(0,10rem)_9rem_6.5rem_7.5rem_2.25rem]"
    : "@min-[880px]:grid-cols-[2rem_minmax(0,1fr)_9rem_6.5rem_7.5rem_2.25rem]";
