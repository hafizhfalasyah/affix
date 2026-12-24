import type { ButtonHTMLAttributes } from 'react';

interface Props extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'className'> {
    variant?: 'primary' | 'plain';
}

const variants = {
    primary:
        'min-h-14 justify-center rounded-control bg-ink px-7 text-sheet transition-transform duration-200 ease-out enabled:hover:-translate-y-0.5 enabled:active:translate-y-px',
    plain: 'min-h-11 underline-offset-8 enabled:hover:underline',
};

export function Button({ variant = 'primary', ...props }: Props) {
    return (
        <button
            className={`inline-flex items-center gap-3 font-semibold disabled:cursor-progress disabled:opacity-60 ${variants[variant]}`}
            {...props}
        />
    );
}
