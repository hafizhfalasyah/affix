import { Head } from '@inertiajs/react';
import IconPencil from '@tabler/icons-react/icons/IconPencil';

import { type Brief, BriefView, MaterialWarning } from '@/components/briefs/brief-view';
import { Button, ButtonLink } from '@/components/ui/button';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';
import { formatDateTime } from '@/lib/date';

interface Props {
    brief: Brief;
    material_warning: string | null;
    can_change_brief: boolean;
    content_id: number;
    title: string;
}

export default function Show({ brief, material_warning, can_change_brief, content_id, title }: Props) {
    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32 print:p-0">
            <Head title={`Brief versi ${brief.version}: ${title}`} />

            <div className="flex flex-col items-start gap-3 wrap-anywhere">
                <PageHeader title={`Brief versi ${brief.version}`}>{title}</PageHeader>
                <p>
                    <span className="font-semibold">{brief.is_active ? 'Dipakai sekarang' : 'Tidak dipakai'}</span>,{' '}
                    {brief.source_label.toLowerCase()} {formatDateTime(brief.created_at)}
                </p>
                {material_warning && <MaterialWarning>{material_warning}</MaterialWarning>}
                <div className="mt-3 flex flex-wrap items-center gap-x-8 gap-y-2 print:hidden">
                    <Button type="button" onClick={() => window.print()}>
                        Cetak brief
                    </Button>
                    {can_change_brief && (
                        <ButtonLink variant="plain" href={`/briefs/${brief.id}/edit`}>
                            <IconPencil aria-hidden="true" className="size-5" />
                            {brief.is_active ? 'Sunting' : 'Sunting dari versi ini'}
                        </ButtonLink>
                    )}
                    <ButtonLink variant="plain" href={`/contents/${content_id}`}>
                        Kembali ke konten
                    </ButtonLink>
                </div>
            </div>

            <BriefView brief={brief} />
        </div>
    );
}

Show.layout = AppLayout;
