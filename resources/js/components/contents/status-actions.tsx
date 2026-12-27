import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';

export interface ModeOption {
    value: string;
    label: string;
    locked_reason: string | null;
}

interface ActionProps {
    contentId: number;
    onDone: () => void;
}

export function Select({ contentId, modes, onDone }: ActionProps & { modes: ModeOption[] }) {
    const { data, setData, post, processing, errors } = useForm({ mode: 'manual' });

    const select = (event: FormEvent) => {
        event.preventDefault();
        post(`/contents/${contentId}/selection`, { onSuccess: onDone });
    };

    return (
        <form onSubmit={select} noValidate className="flex flex-col items-start gap-6">
            <fieldset aria-describedby="mode-error" className="flex flex-col gap-1">
                <legend className="mb-1 font-semibold">Cara membuat videonya</legend>
                {modes.map(({ value, label, locked_reason }) => (
                    <label
                        key={value}
                        className={`flex min-h-11 gap-4 py-2.5 ${locked_reason ? 'cursor-not-allowed' : 'cursor-pointer'}`}
                    >
                        <input
                            type="radio"
                            name="mode"
                            value={value}
                            checked={data.mode === value}
                            disabled={locked_reason !== null}
                            aria-invalid={errors.mode !== undefined}
                            onChange={() => setData('mode', value)}
                            className="mt-0.5 size-5 shrink-0 accent-ink"
                        />
                        <span>
                            <span className="font-semibold">{label}</span>
                            <span className="block text-sm text-muted">
                                {locked_reason ?? 'Anda merekam sendiri dengan ponsel.'}
                            </span>
                        </span>
                    </label>
                ))}
                <FieldError id="mode-error">{errors.mode}</FieldError>
            </fieldset>
            <Button type="submit" disabled={processing}>
                {processing ? 'Memilih…' : 'Pilih ide'}
            </Button>
        </form>
    );
}

/** An action without input. The status line shows why it was refused. */
export function Act({
    url,
    label,
    acting,
    onDone,
}: {
    url: string;
    label: string;
    acting: string;
    onDone: () => void;
}) {
    const { post, processing } = useForm({});

    return (
        <div>
            <Button type="button" disabled={processing} onClick={() => post(url, { onSuccess: onDone })}>
                {processing ? acting : label}
            </Button>
        </div>
    );
}

export function Reopen({ contentId, onDone }: ActionProps) {
    const { delete: destroy, processing } = useForm({});

    return (
        <div>
            <Button
                type="button"
                disabled={processing}
                onClick={() => destroy(`/contents/${contentId}/rejection`, { onSuccess: onDone })}
            >
                {processing ? 'Mengembalikan…' : 'Kembalikan ke Ide'}
            </Button>
        </div>
    );
}

export function ChangeMode({ contentId, mode, onDone }: ActionProps & { mode: ModeOption }) {
    const { put, processing, errors } = useForm({ mode: mode.value });

    return (
        <div className="flex flex-col items-start gap-2">
            {mode.locked_reason ? (
                <p>
                    <span className="font-semibold">{mode.label}</span>
                    <span className="block text-sm text-muted">{mode.locked_reason}</span>
                </p>
            ) : (
                <Button
                    variant="plain"
                    type="button"
                    disabled={processing}
                    onClick={() => put(`/contents/${contentId}/mode`, { onSuccess: onDone })}
                >
                    {processing ? 'Mengganti…' : `Ganti ke mode ${mode.label}`}
                </Button>
            )}
            <FieldError>{errors.mode}</FieldError>
        </div>
    );
}
