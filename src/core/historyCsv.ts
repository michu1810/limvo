import type { WindowHistory } from "./history";

/** The account a history belongs to, as the CSV names it. */
export interface CsvAccount {
  providerId: string;
  name: string;
}

const HEADER = ["account", "name", "period_resets_at", "row", "at", "percent"] as const;

/**
 * The history kept on this computer as CSV, one row per reading: the
 * running period, the one before it, and the peak of each period before
 * that. Times are ISO 8601 in UTC, cells are separated by commas and numbers
 * use a dot, so scripts read the file the same way whatever the language of
 * Windows. Excel set to a language that writes decimals with a comma opens it
 * in one column on a double click; its CSV import reads it as it is.
 */
export function historyCsv(
  histories: Readonly<Record<string, WindowHistory>>,
  accounts: readonly CsvAccount[],
): string {
  const names = new Map(accounts.map((account) => [account.providerId, account.name]));
  const rows: string[][] = [[...HEADER]];
  for (const [providerId, history] of Object.entries(histories)) {
    const name = names.get(providerId) ?? providerId;
    for (const period of history.past ?? []) {
      rows.push([providerId, name, period.resetsAt, "peak", period.resetsAt, number(period.peak)]);
    }
    for (const reading of history.previous?.readings ?? []) {
      rows.push([
        providerId,
        name,
        history.previous?.resetsAt ?? "",
        "reading",
        iso(reading.at),
        number(reading.percent),
      ]);
    }
    for (const reading of history.readings) {
      rows.push([
        providerId,
        name,
        history.resetsAt,
        "reading",
        iso(reading.at),
        number(reading.percent),
      ]);
    }
  }
  return `${rows.map((row) => row.map(cell).join(",")).join("\r\n")}\r\n`;
}

function iso(at: number): string {
  const date = new Date(at);
  return Number.isNaN(date.getTime()) ? "" : date.toISOString();
}

/** Up to two decimals, with a dot. */
function number(value: number): string {
  return Number.isFinite(value) ? String(Math.round(value * 100) / 100) : "";
}

/**
 * Quotes a cell that needs it, and keeps a spreadsheet from running a
 * project name such as `=cmd|...` as a formula.
 */
function cell(value: string): string {
  const safe = /^[=+\-@\t\r]/.test(value) ? `'${value}` : value;
  return /[",\r\n]/.test(safe) ? `"${safe.replaceAll('"', '""')}"` : safe;
}
