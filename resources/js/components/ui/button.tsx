import { Link } from '@inertiajs/react';
import type { ComponentPropsWithRef, ReactNode } from 'react';

type Variant = 'primary' | 'plain';

interface ButtonProps extends Omit<ComponentPropsWithRef<'button'>, 'className'> {
    variant?: Variant;
}

interface ButtonLinkProps {
    href: string;
    variant?: Variant;
    children: ReactNode;
}

const base = 'inline-flex items-center gap-3 font-semibold';
const variants = {
    primary:
        'min-h-14 justify-center rounded-control bg-ink px-7 text-sheet transition-transform duration-200 ease-out not-disabled:hover:-translate-y-0.5 not-disabled:active:translate-y-px',
    plain: 'min-h-11 underline-offset-8 not-disabled:hover:underline',
};

export function Button({ variant = 'primary', ...props }: ButtonProps) {
    return (
        <button className={`${base} disabled:cursor-progress disabled:opacity-60 ${variants[variant]}`} {...props} />
    );
}

export function ButtonLink({ variant = 'primary', ...props }: ButtonLinkProps) {
    return <Link className={`${base} ${variants[variant]}`} {...props} />;
}
