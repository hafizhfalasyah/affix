const dateTime = new Intl.DateTimeFormat('id-ID', {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone: 'Asia/Jakarta',
});

/** Show a stored UTC time in WIB. */
export function formatDateTime(iso: string) {
    return `${dateTime.format(new Date(iso))} WIB`;
}
