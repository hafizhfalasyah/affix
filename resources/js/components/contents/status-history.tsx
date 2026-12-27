import { FormSection } from '@/components/ui/form-section';
import { formatDateTime } from '@/lib/date';

export interface StatusChange {
    id: number;
    from_label: string | null;
    to_label: string;
    mode_label: string | null;
    note: string | null;
    created_at: string;
}

function describe({ from_label, to_label, mode_label }: StatusChange) {
    if (from_label === to_label) {
        return `Mode diganti ke ${mode_label}`;
    }
    return from_label ? `${from_label} ke ${to_label}` : to_label;
}

export function StatusHistory({ changes }: { changes: StatusChange[] }) {
    return (
        <FormSection title="Riwayat status" about="Paling banyak 50 perubahan terbaru, dengan alasan dan catatannya.">
            <ol>
                {changes.map((change) => (
                    <li key={change.id} className="flex flex-col gap-1 border-t border-hair py-4">
                        <div className="flex flex-wrap items-baseline justify-between gap-x-6">
                            <p className="font-semibold">{describe(change)}</p>
                            <p className="text-sm text-muted">{formatDateTime(change.created_at)}</p>
                        </div>
                        {change.note && <p className="wrap-anywhere whitespace-pre-line">{change.note}</p>}
                    </li>
                ))}
            </ol>
        </FormSection>
    );
}
