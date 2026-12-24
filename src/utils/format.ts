const UNITS = ["B", "KB", "MB", "GB", "TB"];

/** A byte count for people: "0 B", "184 KB", "1.9 GB" (base 1024, one decimal). */
export const formatBytes = (bytes: number): string => {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const i = Math.min(Math.floor(Math.log(bytes) / Math.log(1024)), UNITS.length - 1);
  return `${parseFloat((bytes / 1024 ** i).toFixed(1))} ${UNITS[i]}`;
};

/** Transfer speed, e.g. "12.4 MB/s"; "--" before the first measurement. */
export const formatSpeed = (bytesPerSecond: number): string =>
  Number.isFinite(bytesPerSecond) && bytesPerSecond > 0 ? `${formatBytes(bytesPerSecond)}/s` : "--";
