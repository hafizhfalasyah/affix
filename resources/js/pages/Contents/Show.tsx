import { Head, Link, useForm } from '@inertiajs/react';
import { type FormEvent, useRef } from 'react';

import type { AiRequest } from '@/components/ai/ai-request-status';
import { BriefPanel, type BriefPanelProps } from '@/components/briefs/brief-panel';
import type { Brief } from '@/components/briefs/brief-view';
import { Button, ButtonLink } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { TextArea } from '@/components/ui/text-area';
import { AppLayout } from '@/layouts/app-layout';
import { formatDateTime } from '@/lib/date';
import { formatNumber, formatRupiah } from '@/lib/rupiah';

interface Content {
    id: number;
    title: string;
    angle: string;
    rationale: string;
    objective_label: string;
    format_label: string;
    hook_type_label: string;
    status: string;
    status_label: string;
    mode_label: string | null;
    score: number;
    product_id: number;
    product_name: string;
}

interface Breakdown {
    commission: number;
    demand: number;
    material: number;
    visual: number;
    visual_reason: string;
}

interface Basis {
    commission_idr: number;
    sold_count: number | null;
    rating: string | null;
    material_label: string;
}

interface ModeOption {
    value: string;
    label: string;
    locked_reason: string | null;
}

interface AvailableAction {
    action: string;
    locked_reason: string | null;
}

interface Version {
    id: number;
    version: number;
    source_label: string;
    created_at: string;
    is_active: boolean;
}

interface Props {
    content: Content;
    breakdown: Breakdown;
    basis: Basis | null;
    similar_to: { id: number; title: string } | null;
    actions: AvailableAction[];
    mode_options: ModeOption[];
    brief: Brief | null;
    versions: Version[];
    can_change_brief: boolean;
    material_warning: string | null;
    draft_problems: BriefPanelProps['draftProblems'];
    brief_request: AiRequest | null;
}

interface ActionProps {
    contentId: number;
    onDone: () => void;
}

const textLink = 'font-semibold underline underline-offset-4 wrap-anywhere';

function Plan({ content, similar }: { content: Content; similar: Props['similar_to'] }) {
    const details = [
        { label: 'Tujuan', value: content.objective_label },
        { label: 'Format', value: content.format_label },
        { label: 'Hook', value: content.hook_type_label },
        ...(content.mode_label ? [{ label: 'Mode', value: content.mode_label }] : []),
    ];

    return (
        <FormSection title="Rencana" about="Usulan AI dari fakta produk dan catatan riset.">
            <p className="wrap-anywhere">{content.rationale}</p>
            <dl className="grid gap-x-8 gap-y-3 md:grid-cols-2">
                {details.map(({ label, value }) => (
                    <div key={label}>
                        <dt className="text-sm text-muted">{label}</dt>
                        <dd className="font-semibold">{value}</dd>
                    </div>
                ))}
            </dl>
            <p>
                Produk:{' '}
                <Link href={`/products/${content.product_id}/edit`} className={textLink}>
                    {content.product_name}
                </Link>
            </p>
            {similar && (
                <p>
                    Mirip dengan{' '}
                    <Link href={`/contents/${similar.id}`} className={textLink}>
                        {similar.title}
                    </Link>
                </p>
            )}
        </FormSection>
    );
}

function Score({ total, breakdown, basis }: { total: number; breakdown: Breakdown; basis: Basis | null }) {
    const demand = basis && [
        basis.sold_count === null ? 'Belum diisi' : `${formatNumber(basis.sold_count)} terjual`,
        basis.rating === null ? 'penilaian belum diisi' : `penilaian ${formatNumber(basis.rating)}`,
    ];
    const parts = [
        {
            label: 'Komisi per order',
            points: breakdown.commission,
            reason: basis && formatRupiah(basis.commission_idr),
        },
        { label: 'Jumlah terjual', points: breakdown.demand, reason: demand?.join(', ') },
        { label: 'Bahan rekaman', points: breakdown.material, reason: basis?.material_label },
        { label: 'Kekuatan visual, dinilai AI', points: breakdown.visual, reason: breakdown.visual_reason },
    ];

    return (
        <FormSection
            title="Skor"
            about={
                basis
                    ? 'Perkiraan awal, bukan jaminan. Penilaian produk yang rendah mengurangi poin jumlah terjual.'
                    : 'Skor ini tetap seperti saat idenya dipilih, walaupun data produk berubah.'
            }
        >
            <p className="text-lead font-semibold">{total} dari 100</p>
            <dl>
                {parts.map(({ label, points, reason }) => (
                    <div
                        key={label}
                        className="grid grid-cols-[minmax(0,1fr)_auto] gap-x-6 gap-y-1 border-t border-hair py-4"
                    >
                        <dt className="font-semibold">{label}</dt>
                        <dd className="font-semibold">{points} dari 25</dd>
                        {reason && <dd className="col-span-full text-muted wrap-anywhere">{reason}</dd>}
                    </div>
                ))}
            </dl>
        </FormSection>
    );
}

function Select({ contentId, modes, onDone }: ActionProps & { modes: ModeOption[] }) {
    const { data, setData, post, processing, errors } = useForm({ mode: 'manual' });

    const select = (event: FormEvent) => {
        event.preventDefault();
        post(`/contents/${contentId}/selection`, { onSuccess: onDone });
    };

    return (
        <form onSubmit={select} noValidate className="flex flex-col items-start gap-6">
            <fieldset aria-describedby="mode-error" className="flex flex-col gap-1">
                <legend className="mb-1 font-semibold">Cara membuat videonya</legend>
                {modes.map(({ value, label, locked_reason }) => (
                    <label
                        key={value}
                        className={`flex min-h-11 gap-4 py-2.5 ${locked_reason ? 'cursor-not-allowed' : 'cursor-pointer'}`}
                    >
                        <input
                            type="radio"
                            name="mode"
                            value={value}
                            checked={data.mode === value}
                            disabled={locked_reason !== null}
                            aria-invalid={errors.mode !== undefined}
                            onChange={() => setData('mode', value)}
                            className="mt-0.5 size-5 shrink-0 accent-ink"
                        />
                        <span>
                            <span className="font-semibold">{label}</span>
                            <span className="block text-sm text-muted">
                                {locked_reason ?? 'Anda merekam sendiri dengan ponsel.'}
                            </span>
                        </span>
                    </label>
                ))}
                <FieldError id="mode-error">{errors.mode}</FieldError>
            </fieldset>
            <Button type="submit" disabled={processing}>
                {processing ? 'Memilih…' : 'Pilih ide'}
            </Button>
        </form>
    );
}

function Reject({ contentId }: { contentId: number }) {
    const { data, setData, post, processing, errors } = useForm({ reason: '' });

    const reject = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const form = event.currentTarget;
        post(`/contents/${contentId}/rejection`, {
            preserveScroll: 'errors',
            onError: () => form.querySelector<HTMLElement>('#reason')?.focus(),
        });
    };

    return (
        <form onSubmit={reject} noValidate className="flex flex-col gap-6">
            <TextArea
                id="reason"
                label="Alasan"
                hint="Contoh: sulit direkam sendirian."
                required
                maxLength={1000}
                value={data.reason}
                error={errors.reason}
                onChange={(event) => setData('reason', event.target.value)}
            />
            <div>
                <Button variant="plain" type="submit" disabled={processing}>
                    {processing ? 'Menolak…' : 'Tolak ide'}
                </Button>
            </div>
        </form>
    );
}

function Reopen({ contentId, onDone }: ActionProps) {
    const { delete: destroy, processing, ...form } = useForm({});
    const errors: Record<string, string | undefined> = form.errors;

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                type="button"
                disabled={processing}
                onClick={() => destroy(`/contents/${contentId}/rejection`, { onSuccess: onDone })}
            >
                {processing ? 'Mengembalikan…' : 'Kembalikan ke Ide'}
            </Button>
            <FieldError>{errors.content}</FieldError>
        </div>
    );
}

function Versions({ versions }: { versions: Version[] }) {
    return (
        <FormSection
            title="Versi brief"
            about="Paling banyak 20 versi terbaru. Versi lama bisa dibuka dan dipakai lagi."
        >
            <ul>
                {versions.map(({ id, version, source_label, created_at, is_active }) => (
                    <li key={id} className="flex flex-wrap items-baseline gap-x-6 border-t border-hair py-2">
                        <Link href={`/briefs/${id}`} className={`${textLink} flex min-h-11 items-center`}>
                            Versi {version}
                        </Link>
                        <span>
                            {source_label}
                            {is_active && ', dipakai sekarang'}
                        </span>
                        <span className="text-sm text-muted">{formatDateTime(created_at)}</span>
                    </li>
                ))}
            </ul>
        </FormSection>
    );
}

export default function Show({
    content,
    breakdown,
    basis,
    similar_to,
    actions,
    mode_options,
    brief,
    versions,
    can_change_brief,
    material_warning,
    draft_problems,
    brief_request,
}: Props) {
    const statusRef = useRef<HTMLParagraphElement>(null);
    const selectAction = actions.find(({ action }) => action === 'select');
    const can = (name: string) => actions.some(({ action }) => action === name);

    // The form that was submitted disappears with the old status...
    const focusStatus = () => statusRef.current?.focus();

    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32">
            <Head title={content.title} />

            <div className="flex flex-col items-start gap-3 wrap-anywhere">
                <PageHeader title={content.title}>{content.angle}</PageHeader>
                <p ref={statusRef} tabIndex={-1} className="font-semibold outline-none">
                    Status: {content.status_label}
                </p>
                <ButtonLink variant="plain" href="/ideas">
                    Lihat semua ide
                </ButtonLink>
            </div>

            <div>
                {(brief || can_change_brief) && (
                    <BriefPanel
                        contentId={content.id}
                        brief={brief}
                        request={brief_request}
                        draftProblems={draft_problems}
                        materialWarning={material_warning}
                        canChange={can_change_brief}
                    />
                )}
                <Plan content={content} similar={similar_to} />
                <Score total={content.score} breakdown={breakdown} basis={basis} />
                {selectAction && (
                    <FormSection title="Pilih" about="Ide yang dipilih lanjut ke pembuatan brief.">
                        {selectAction.locked_reason ? (
                            <p>{selectAction.locked_reason}</p>
                        ) : (
                            <Select contentId={content.id} modes={mode_options} onDone={focusStatus} />
                        )}
                    </FormSection>
                )}
                {can('reject') && (
                    <FormSection title="Tolak" about="Ide yang ditolak bisa dikembalikan lagi.">
                        <Reject contentId={content.id} />
                    </FormSection>
                )}
                {can('reopen') && (
                    <FormSection title="Kembalikan" about="Ide ini kembali ke daftar yang menunggu.">
                        <Reopen contentId={content.id} onDone={focusStatus} />
                    </FormSection>
                )}
                {versions.length > 0 && <Versions versions={versions} />}
            </div>
        </div>
    );
}

Show.layout = AppLayout;
