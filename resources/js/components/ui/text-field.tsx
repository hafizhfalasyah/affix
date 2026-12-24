import IconAlertCircle from '@tabler/icons-react/icons/IconAlertCircle';
import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    id: string;
    label: string;
    error?: string;
}

export function TextField({ id, label, error, ...props }: Props) {
    return (
        <div className="flex flex-col gap-2">
            <label htmlFor={id} className="font-semibold">
                {label}
            </label>
            <input
                id={id}
                name={id}
                aria-invalid={error !== undefined}
                aria-describedby={`${id}-error`}
                className="min-h-14 w-full rounded-control border border-muted bg-sheet px-4 aria-invalid:border-2 aria-invalid:border-mark"
                {...props}
            />
            <p id={`${id}-error`} role="alert" className="flex gap-2 text-sm empty:-mt-2">
                {error && (
                    <>
                        <IconAlertCircle aria-hidden="true" className="size-5 shrink-0 text-mark" />
                        {error}
                    </>
                )}
            </p>
        </div>
    );
}
