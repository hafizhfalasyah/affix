import type { ReactNode } from 'react';

interface Props {
    title: string;
    children: ReactNode;
}

export function PageHeader({ title, children }: Props) {
    return (
        <header className="flex flex-col gap-4">
            <h1 className="text-title font-[620] font-stretch-108%">{title}</h1>
            <p className="max-w-[36ch] text-lead">{children}</p>
        </header>
    );
}
