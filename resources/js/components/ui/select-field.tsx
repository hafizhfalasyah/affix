import IconChevronDown from '@tabler/icons-react/icons/IconChevronDown';
import type { SelectHTMLAttributes } from 'react';

import { FieldError } from '@/components/ui/field-error';

interface Props extends SelectHTMLAttributes<HTMLSelectElement> {
    id: string;
    label: string;
    hint?: string;
    error?: string;
}

export function SelectField({ id, label, hint, error, ...props }: Props) {
    return (
        <div className="flex min-w-0 flex-col gap-2">
            <label htmlFor={id} className="font-semibold">
                {label}
            </label>
            <div className="relative">
                <select
                    id={id}
                    name={id}
                    aria-invalid={error !== undefined}
                    aria-describedby={`${id}-hint ${id}-error`}
                    className="min-h-14 w-full appearance-none rounded-control border border-muted bg-sheet pr-12 pl-4 text-ellipsis aria-invalid:border-2 aria-invalid:border-mark"
                    {...props}
                />
                <IconChevronDown
                    aria-hidden="true"
                    className="pointer-events-none absolute inset-y-0 right-4 my-auto size-5"
                />
            </div>
            {hint && (
                <p id={`${id}-hint`} className="text-sm text-muted">
                    {hint}
                </p>
            )}
            <FieldError id={`${id}-error`}>{error}</FieldError>
        </div>
    );
}
