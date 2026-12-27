import type { ReactNode } from 'react';

interface Props {
    title: string;
    about: string;
    children: ReactNode;
}

export function FormSection({ title, about, children }: Props) {
    return (
        <section className="grid gap-x-10 gap-y-6 border-t border-hair py-10 lg:grid-cols-[17rem_minmax(0,44rem)]">
            <div className="flex break-after-avoid flex-col gap-2">
                <h2 className="text-lead font-semibold">{title}</h2>
                <p className="max-w-[44ch] text-sm text-muted">{about}</p>
            </div>
            <div className="flex min-w-0 flex-col gap-6">{children}</div>
        </section>
    );
}
