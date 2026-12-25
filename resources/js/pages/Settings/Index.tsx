import { Head, useForm } from '@inertiajs/react';
import IconExternalLink from '@tabler/icons-react/icons/IconExternalLink';

import { type AiRequest, AiRequestStatus } from '@/components/ai/ai-request-status';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field-error';
import { FormSection } from '@/components/ui/form-section';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';

interface Props {
    ai_ready: boolean;
    sent_today: number;
    ai_request: AiRequest | null;
}

function ConnectionTest({ running }: { running: boolean }) {
    const { post, processing, ...form } = useForm({});
    const errors: Record<string, string | undefined> = form.errors;

    return (
        <div className="flex flex-col items-start gap-2">
            <Button
                type="button"
                disabled={processing || running}
                onClick={() => post('/ai-tests', { preserveScroll: true })}
            >
                {processing || running ? 'Menguji…' : 'Uji sambungan AI'}
            </Button>
            <p className="text-sm text-muted">Mengirim satu pesan pendek dan memakai sedikit kuota.</p>
            <FieldError>{errors.ai_test}</FieldError>
        </div>
    );
}

function MissingKey() {
    return (
        <div className="flex flex-col gap-2">
            <p className="font-semibold">Kunci Gemini belum ada</p>
            <ol className="list-decimal space-y-1 pl-5">
                <li>Buat kunci di Google AI Studio.</li>
                <li>
                    Tulis <code>AI_PROVIDER=gemini</code> dan <code>GEMINI_API_KEY</code> di berkas <code>.env</code>.
                </li>
                <li>
                    Jalankan ulang <code>laravel dev</code>.
                </li>
            </ol>
            <p>Tanpa kunci, bagian lain AFFIX tetap berjalan.</p>
        </div>
    );
}

export default function Index({ ai_ready, sent_today, ai_request }: Props) {
    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 md:px-10 md:pt-32">
            <Head title="Pengaturan" />

            <PageHeader title="Pengaturan">Sambungan ke layanan yang dipakai AFFIX.</PageHeader>
            <FormSection
                title="AI teks"
                about="Gemini menulis ide dan brief. Google bisa memakai data dari kuota gratis untuk mengembangkan produknya."
            >
                <div className="flex flex-col items-start gap-1">
                    <p className="font-semibold">Permintaan hari ini</p>
                    <p className="text-lead">{sent_today}</p>
                    <a
                        href="https://aistudio.google.com/rate-limit"
                        target="_blank"
                        rel="noopener noreferrer"
                        className="flex min-h-11 items-center gap-2 font-semibold underline underline-offset-8"
                    >
                        Lihat batas kuota di AI Studio
                        <IconExternalLink aria-hidden="true" className="size-5" />
                        <span className="sr-only">(tab baru)</span>
                    </a>
                </div>
                {ai_ready ? <ConnectionTest running={ai_request?.status === 'pending'} /> : <MissingKey />}
                <div className="flex flex-col gap-2">
                    <h3 className="text-sm text-muted">Permintaan terakhir</h3>
                    <AiRequestStatus request={ai_request} />
                </div>
            </FormSection>
        </div>
    );
}

Index.layout = AppLayout;
