import { useForm } from '@inertiajs/react';
import { useState } from 'react';

import { FieldError } from '@/components/ui/field-error';
import { FilePicker } from '@/components/ui/file-picker';
import { FormSection } from '@/components/ui/form-section';
import { formatDateTime } from '@/lib/date';
import { formatNumber } from '@/lib/rupiah';

export interface Video {
    id: number;
    original_name: string;
    size_bytes: number;
    created_at: string;
}

interface Props {
    contentId: number;
    video: Video | null;
    canUpload: boolean;
    onDone: () => void;
}

const MEGABYTE = 1024 * 1024;
const MAX_MEGABYTES = 500;

function findProblem(file: File) {
    if (!/\.(mp4|mov)$/i.test(file.name)) {
        return `${file.name}: bukan MP4 atau MOV.`;
    }
    return file.size > MAX_MEGABYTES * MEGABYTE ? `${file.name}: lebih dari ${MAX_MEGABYTES} MB.` : undefined;
}

function Player({ video }: { video: Video }) {
    const [failed, setFailed] = useState(false);

    return (
        <div className="flex flex-col items-start gap-3">
            <video
                controls
                playsInline
                preload="metadata"
                src={`/final-videos/${video.id}`}
                aria-label={`Video final ${video.original_name}`}
                onError={() => setFailed(true)}
                className="aspect-9/16 h-[70svh] max-w-full rounded-control bg-sheet object-contain"
            />
            <div className="wrap-anywhere">
                <p className="font-semibold">{video.original_name}</p>
                <p className="text-sm text-muted">
                    {formatNumber(video.size_bytes / MEGABYTE)} MB, diunggah {formatDateTime(video.created_at)}
                </p>
            </div>
            {failed && (
                <FieldError>
                    Browser ini tidak bisa memutar videonya. Ekspor ulang sebagai MP4 dengan codec H.264, lalu unggah
                    lagi saat Produksi.
                </FieldError>
            )}
        </div>
    );
}

export function FinalVideo({ contentId, video, canUpload, onDone }: Props) {
    const [problem, setProblem] = useState<string>();
    const { transform, post, processing, progress } = useForm<{ video: File | null }>({ video: null });

    const upload = ([file]: File[]) => {
        const found = findProblem(file);
        setProblem(found);
        if (found) {
            return;
        }

        const stopped = () => setProblem(`${file.name}: unggahan terhenti dan tidak tersimpan. Pilih lagi videonya.`);
        transform(() => ({ video: file }));
        post(`/contents/${contentId}/final-videos`, {
            preserveScroll: 'errors',
            onSuccess: onDone,
            // Another action on this page during an upload stops it...
            onCancel: stopped,
            onNetworkError: () => {
                stopped();
                return false;
            },
            // Too slow for the server's limits, which keeps nothing...
            onHttpException: ({ status }) => {
                if (status === 408 || status === 503) {
                    stopped();
                    return false;
                }
            },
            onError: (errors) => setProblem(errors.video && `${file.name}: ${errors.video}`),
        });
    };

    return (
        <FormSection
            title="Video final"
            about={
                canUpload
                    ? `MP4 atau MOV, maksimal ${MAX_MEGABYTES} MB. Biarkan halaman ini terbuka selama mengunggah.`
                    : 'Video hanya bisa diganti saat Produksi. Dari Review, minta revisi dulu.'
            }
        >
            {video ? <Player key={video.id} video={video} /> : <p>Belum ada video.</p>}
            {/* Moving on to Review stops an upload, and the owner must still see that... */}
            {(canUpload || problem) && (
                <div className="flex flex-col gap-2">
                    {canUpload && (
                        <FilePicker
                            accept=".mp4,.mov"
                            variant={video ? 'outline' : 'primary'}
                            uploading={processing}
                            percentage={progress?.percentage}
                            errorId="video-error"
                            onPick={upload}
                        >
                            {video ? 'Ganti video' : 'Pilih video'}
                        </FilePicker>
                    )}
                    <FieldError id="video-error">{problem}</FieldError>
                </div>
            )}
        </FormSection>
    );
}
