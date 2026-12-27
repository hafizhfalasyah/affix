import type { TextareaHTMLAttributes } from 'react';

import { FieldError } from '@/components/ui/field-error';

interface Props extends TextareaHTMLAttributes<HTMLTextAreaElement> {
    id: string;
    label: string;
    hint?: string;
    error?: string;
}

export function TextArea({ id, label, hint, error, rows = 4, ...props }: Props) {
    return (
        <div className="flex flex-col gap-2">
            <label htmlFor={id} className="font-semibold">
                {label}
            </label>
            <textarea
                id={id}
                name={id}
                rows={rows}
                // Growing with the text ignores `rows`, so the same height becomes the minimum...
                style={{ minHeight: `calc(${rows}lh + 1.875rem)` }}
                aria-invalid={error !== undefined}
                aria-describedby={`${id}-hint ${id}-error`}
                className="field-sizing-content max-h-96 w-full rounded-control border border-muted bg-sheet px-4 py-3.5 aria-invalid:border-2 aria-invalid:border-mark"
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
