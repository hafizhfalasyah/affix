import type { InputHTMLAttributes } from 'react';

import { FieldError } from '@/components/ui/field-error';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    id: string;
    label: string;
    hint?: string;
    error?: string;
}

export function TextField({ id, label, hint, error, ...props }: Props) {
    return (
        <div className="flex flex-col gap-2">
            <label htmlFor={id} className="font-semibold">
                {label}
            </label>
            <input
                id={id}
                name={id}
                aria-invalid={error !== undefined}
                aria-describedby={`${id}-hint ${id}-error`}
                className="min-h-14 w-full rounded-control border border-muted bg-sheet px-4 aria-invalid:border-2 aria-invalid:border-mark"
                {...props}
            />
            {hint && (
                <p id={`${id}-hint`} className="text-sm text-muted">
                    {hint}
                </p>
            )}
            <FieldError id={`${id}-error`}>{error}</FieldError>
        </div>
    );
}
