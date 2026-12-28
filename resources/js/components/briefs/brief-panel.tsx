import { useForm } from '@inertiajs/react';
import IconPencil from '@tabler/icons-react/icons/IconPencil';
import IconPrinter from '@tabler/icons-react/icons/IconPrinter';
import IconRefresh from '@tabler/icons-react/icons/IconRefresh';
import { useEffect, useRef } from 'react';

import { type AiRequest, AiRequestStatus } from '@/components/ai/ai-request-status';
import { type Brief, BriefView, MaterialWarning } from '@/components/briefs/brief-view';
import { type Delivery, TelegramDelivery } from '@/components/briefs/telegram-delivery';
import type { TelegramStatus } from '@/components/settings/telegram-connection';
import { Button, ButtonLink } from '@/components/ui/button';
import { CopyButton } from '@/components/ui/copy-button';
import { FieldError } from '@/components/ui/field-error';
import { FormSection } from '@/components/ui/form-section';
import { formatDateTime } from '@/lib/date';

export interface BriefPanelProps {
    contentId: number;
    brief: Brief | null;
    request: AiRequest | null;
    /** The rules that the last AI answer broke, or `null` when no draft waits for repair. */
    draftProblems: { field: string; message: string }[] | null;
    materialWarning: string | null;
    canChange: boolean;
    telegram: TelegramStatus;
    delivery: Delivery | null;
}

function Generate({ contentId, again, waiting }: { contentId: number; again: boolean; waiting: boolean }) {
    const { post, processing, ...form } = useForm({});
    const errors: Record<string, string | undefined> = form.errors;
    const running = processing || waiting;

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                variant={again ? 'plain' : 'primary'}
                type="button"
                disabled={running}
                onClick={() => post(`/contents/${contentId}/brief-requests`, { preserveScroll: true })}
            >
                {again && <IconRefresh aria-hidden="true" className="size-5" />}
                {running ? 'Membuat…' : again ? 'Buat ulang dengan AI' : 'Buat brief'}
            </Button>
            <FieldError>{errors.brief_request}</FieldError>
        </div>
    );
}

function ChooseHook({ contentId, version, hook }: { contentId: number; version: number; hook: number }) {
    const { put, processing, errors } = useForm({ version, hook });

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                variant="plain"
                type="button"
                disabled={processing}
                onClick={() => put(`/contents/${contentId}/hook`, { preserveScroll: true })}
            >
                {processing ? 'Mengganti…' : 'Pakai hook ini'}
                <span className="sr-only">, pilihan {hook + 1}</span>
            </Button>
            <FieldError>{errors.hook}</FieldError>
        </div>
    );
}

export function BriefPanel({
    contentId,
    brief,
    request,
    draftProblems,
    materialWarning,
    canChange,
    telegram,
    delivery,
}: BriefPanelProps) {
    const statusRef = useRef<HTMLDivElement>(null);
    const shownId = useRef(brief?.id);

    useEffect(() => {
        if (shownId.current === brief?.id) {
            return;
        }
        shownId.current = brief?.id;
        // The button that was pressed is gone with the old version...
        if (document.activeElement === document.body) {
            statusRef.current?.focus({ preventScroll: true });
        }
    }, [brief?.id]);

    return (
        <>
            <FormSection
                title="Brief"
                about="Panduan merekam langkah demi langkah. Setiap perubahan menjadi versi baru."
            >
                {materialWarning && <MaterialWarning>{materialWarning}</MaterialWarning>}
                <div ref={statusRef} role="status" tabIndex={-1} className="outline-none">
                    {brief ? (
                        <>
                            <p className="font-semibold">
                                Versi {brief.version}, {brief.source_label.toLowerCase()}
                            </p>
                            <p className="text-sm text-muted">{formatDateTime(brief.created_at)}</p>
                        </>
                    ) : (
                        <p>Belum ada brief.</p>
                    )}
                </div>
                <div className="flex flex-wrap items-start gap-x-8 gap-y-2">
                    {brief && canChange && (
                        <ButtonLink variant="plain" href={`/briefs/${brief.id}/edit`}>
                            <IconPencil aria-hidden="true" className="size-5" />
                            Sunting
                        </ButtonLink>
                    )}
                    {brief && (
                        <ButtonLink variant="plain" href={`/briefs/${brief.id}`}>
                            <IconPrinter aria-hidden="true" className="size-5" />
                            Tampilan cetak
                        </ButtonLink>
                    )}
                    {canChange && (
                        <Generate
                            contentId={contentId}
                            again={brief !== null}
                            waiting={request?.status === 'pending'}
                        />
                    )}
                </div>
                {brief && (
                    <div key={brief.id} className="flex flex-wrap items-start gap-x-8 gap-y-2">
                        <CopyButton label="Narasi" text={brief.copy_text.narration} />
                        <CopyButton label="Caption" text={brief.copy_text.caption} />
                        <CopyButton label="Brief lengkap" text={brief.copy_text.full} />
                    </div>
                )}
                {brief && (
                    <TelegramDelivery
                        key={`telegram-${brief.id}`}
                        briefId={brief.id}
                        telegram={telegram}
                        delivery={delivery}
                    />
                )}
                {draftProblems && (
                    <div className="flex flex-col items-start gap-2">
                        <p className="font-semibold">Brief dari AI hampir jadi</p>
                        {draftProblems.length > 0 && (
                            <ul className="list-disc space-y-1 pl-5 wrap-anywhere">
                                {draftProblems.map(({ field, message }) => (
                                    <li key={`${field}-${message}`}>{message}</li>
                                ))}
                            </ul>
                        )}
                        <ButtonLink variant="plain" href={`/contents/${contentId}/briefs/create`}>
                            <IconPencil aria-hidden="true" className="size-5" />
                            Perbaiki sendiri
                        </ButtonLink>
                    </div>
                )}
                {request && <AiRequestStatus request={request} />}
            </FormSection>
            {brief && (
                <BriefView
                    key={brief.id}
                    brief={brief}
                    hookAction={
                        canChange
                            ? (hook) => <ChooseHook contentId={contentId} version={brief.version} hook={hook} />
                            : undefined
                    }
                />
            )}
        </>
    );
}
