const dateTime = new Intl.DateTimeFormat('id-ID', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Asia/Jakarta',
});
const time = new Intl.DateTimeFormat('id-ID', { timeStyle: 'short', timeZone: 'Asia/Jakarta' });
// A date without a time is read as midnight UTC, so it is also written in UTC...
const day = new Intl.DateTimeFormat('id-ID', { weekday: 'long', timeZone: 'UTC' });
const date = new Intl.DateTimeFormat('id-ID', { dateStyle: 'medium', timeZone: 'UTC' });
const range = new Intl.DateTimeFormat('id-ID', { dateStyle: 'long', timeZone: 'UTC' });

const WIB_OFFSET_MS = 7 * 60 * 60 * 1000;

/** Show a stored UTC time in WIB. */
export function formatDateTime(iso: string) {
    return `${dateTime.format(new Date(iso))} WIB`;
}

/** Show only the clock time of a stored UTC time in WIB. */
export function formatTime(iso: string) {
    return `${time.format(new Date(iso))} WIB`;
}

/** Show the day name of a date such as "2026-12-24". */
export function formatDayName(isoDate: string) {
    return day.format(new Date(isoDate));
}

export function formatDate(isoDate: string) {
    return date.format(new Date(isoDate));
}

export function formatDateRange(from: string, to: string) {
    return range.formatRange(new Date(from), new Date(to));
}

/** Turn a stored UTC time into the value of a `datetime-local` input, which the owner reads as WIB. */
export function toWibInput(iso: string) {
    return new Date(Date.parse(iso) + WIB_OFFSET_MS).toISOString().slice(0, 16);
}
