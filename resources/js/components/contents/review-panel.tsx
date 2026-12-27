import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';
import { FormSection } from '@/components/ui/form-section';
import { TextField } from '@/components/ui/text-field';
import { formatDateTime, formatDayName, toWibInput } from '@/lib/date';

export interface Check {
    key: string;
    text: string;
    is_checked: boolean;
}

interface Props {
    contentId: number;
    videoId: number;
    checks: Check[];
    suggestedSlot: string;
    onScheduled: () => void;
}

interface ScheduleProps extends Omit<Props, 'videoId' | 'checks'> {
    /** Ticks that are not saved yet would not count. */
    unsaved: boolean;
}

function Schedule({ contentId, suggestedSlot, unsaved, onScheduled }: ScheduleProps) {
    const suggestion = toWibInput(suggestedSlot);
    const { data, setData, post, processing, errors } = useForm({ planned_at: suggestion });

    const schedule = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = event.currentTarget;
        post(`/contents/${contentId}/schedule`, {
            preserveScroll: 'errors',
            onSuccess: onScheduled,
            onError: () => form.querySelector('input')?.focus(),
        });
    };

    return (
        <form onSubmit={schedule} noValidate className="flex flex-col items-start gap-6">
            <TextField
                id="planned_at"
                type="datetime-local"
                label="Waktu tayang (WIB)"
                hint={`Saran: ${formatDayName(suggestion.slice(0, 10))}, ${formatDateTime(suggestedSlot)}. Hari dan jam ini tebakan awal, belum dari data Anda.`}
                required
                value={data.planned_at}
                error={errors.planned_at}
                onChange={(event) => setData('planned_at', event.target.value)}
            />
            <div className="flex flex-wrap items-center gap-x-6 gap-y-2">
                <Button type="submit" disabled={processing || unsaved}>
                    {processing ? 'Menyimpan…' : 'Simpan jadwal'}
                </Button>
                {unsaved && <p>Simpan perubahan checklist dulu.</p>}
            </div>
        </form>
    );
}

export function ReviewPanel({ contentId, videoId, checks, suggestedSlot, onScheduled }: Props) {
    const saved = checks.filter(({ is_checked }) => is_checked).map(({ key }) => key);
    const missing = checks.filter(({ is_checked }) => !is_checked);
    const { data, setData, put, processing, errors } = useForm({ video_id: videoId, checks: saved });
    const changed = checks.filter(({ key, is_checked }) => data.checks.includes(key) !== is_checked).length;

    const toggle = (key: string) =>
        setData(
            'checks',
            data.checks.includes(key) ? data.checks.filter((other) => other !== key) : [...data.checks, key],
        );

    const save = (event: FormEvent) => {
        event.preventDefault();
        put(`/contents/${contentId}/checks`, { preserveScroll: true });
    };

    return (
        <>
            <FormSection
                title="Checklist"
                about="Putar videonya, lalu centang yang sudah Anda pastikan. Revisi mengosongkan checklist ini."
            >
                <form onSubmit={save} noValidate className="flex flex-col items-start gap-6">
                    <fieldset aria-describedby="checks-error" className="flex flex-col gap-1">
                        <legend className="sr-only">Yang harus benar sebelum dijadwalkan</legend>
                        {checks.map(({ key, text }) => (
                            <label key={key} className="flex min-h-11 cursor-pointer gap-4 py-2.5">
                                <input
                                    type="checkbox"
                                    checked={data.checks.includes(key)}
                                    onChange={() => toggle(key)}
                                    className="mt-0.5 size-5 shrink-0 accent-ink"
                                />
                                {text}
                            </label>
                        ))}
                        <FieldError id="checks-error">{errors.checks}</FieldError>
                    </fieldset>
                    <div className="flex flex-wrap items-center gap-x-6 gap-y-2">
                        <Button type="submit" variant={missing.length > 0 ? 'primary' : 'plain'} disabled={processing}>
                            {processing ? 'Menyimpan…' : 'Simpan checklist'}
                        </Button>
                        <p role="status">{changed > 0 && `${changed} perubahan belum disimpan.`}</p>
                    </div>
                </form>
            </FormSection>
            <FormSection title="Jadwal" about="Dicatat di AFFIX dulu. Penjadwalannya tetap di TikTok Studio.">
                {missing.length > 0 ? (
                    <div className="flex flex-col gap-3">
                        <p>Jadwal terbuka setelah checklist lengkap dan disimpan. Yang masih kurang:</p>
                        <ul className="list-disc space-y-1 pl-5">
                            {missing.map(({ key, text }) => (
                                <li key={key}>{text}</li>
                            ))}
                        </ul>
                    </div>
                ) : (
                    <Schedule
                        contentId={contentId}
                        suggestedSlot={suggestedSlot}
                        unsaved={changed > 0}
                        onScheduled={onScheduled}
                    />
                )}
            </FormSection>
        </>
    );
}
