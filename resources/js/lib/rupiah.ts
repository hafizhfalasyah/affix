const currency = new Intl.NumberFormat('id-ID', { style: 'currency', currency: 'IDR', maximumFractionDigits: 0 });
const plain = new Intl.NumberFormat('id-ID', { maximumFractionDigits: 2 });

const MAX_PRICE = 1_000_000_000;

export function formatRupiah(amount: number) {
    return currency.format(amount);
}

export function formatNumber(value: number | string) {
    return plain.format(Number(value));
}

/** Read "99.999" as 99999. Any other text is returned as typed, so the server can refuse it. */
export function parseWhole(text: string) {
    const typed = text.trim();
    return /^\d{1,3}(\.\d{3})+$/.test(typed) ? typed.replaceAll('.', '') : typed;
}

/** Read "7,25" and "7.25" as 7.25. */
export function parseDecimal(text: string) {
    return text.trim().replace(',', '.');
}

/** Preview the server's rule while typing. `null` means a value is missing or not valid yet. */
export function commissionPerOrder(price: string, percent: string) {
    const amount = parseWhole(price);
    const rate = parseDecimal(percent);
    if (!/^\d+$/.test(amount) || !/^\d+(\.\d{0,2})?$/.test(rate)) {
        return null;
    }
    if (Number(amount) < 1 || Number(amount) > MAX_PRICE || Number(rate) > 100) {
        return null;
    }
    // Hundredths of a percent keep the sum in whole numbers...
    return Math.floor((Number(amount) * Math.round(Number(rate) * 100)) / 10_000);
}
