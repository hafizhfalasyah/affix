import { Head, Link } from '@inertiajs/react';

import { ButtonLink } from '@/components/ui/button';
import { PageHeader } from '@/components/ui/page-header';
import { AppLayout } from '@/layouts/app-layout';
import { formatDate, formatDateRange, formatDayName, formatTime } from '@/lib/date';

interface Entry {
    id: number;
    title: string;
    product_name: string;
    status_label: string;
    at: string;
}

interface Day {
    date: string;
    contents: Entry[];
}

interface Props {
    days: Day[];
    today: string;
    is_current_week: boolean;
    previous_week: string;
    next_week: string;
}

function Entries({ entries }: { entries: Entry[] }) {
    return (
        <ul className="flex flex-col gap-4">
            {entries.map((entry) => (
                <li
                    key={entry.id}
                    className="group relative grid min-h-11 gap-x-6 gap-y-1 wrap-anywhere md:grid-cols-[7rem_minmax(0,1fr)]"
                >
                    <p className="font-semibold">{formatTime(entry.at)}</p>
                    <div className="min-w-0">
                        <h3 className="font-semibold">
                            <Link
                                href={`/contents/${entry.id}`}
                                className="underline-offset-4 group-hover:underline after:absolute after:inset-0"
                            >
                                {entry.title}
                            </Link>
                        </h3>
                        <p className="text-sm text-muted">
                            {entry.status_label} · {entry.product_name}
                        </p>
                    </div>
                </li>
            ))}
        </ul>
    );
}

export default function Index({ days, today, is_current_week, previous_week, next_week }: Props) {
    const isEmpty = days.every(({ contents }) => contents.length === 0);

    return (
        <div data-solid-bar className="flex flex-col gap-10 px-5 pt-20 pb-20 md:px-10 md:pt-32">
            <Head title="Kalender" />

            <PageHeader title="Kalender">Jadwal dan video tayang per minggu, dalam WIB.</PageHeader>

            <section aria-labelledby="minggu" className="flex flex-col gap-4">
                <div className="flex flex-wrap items-center justify-between gap-x-8 gap-y-1">
                    <h2 id="minggu" className="text-lead font-semibold">
                        {formatDateRange(days[0].date, days[6].date)}
                    </h2>
                    <nav aria-label="Minggu" className="flex flex-wrap gap-x-6">
                        <ButtonLink variant="plain" href={`/calendar?week=${previous_week}`}>
                            Minggu sebelumnya
                        </ButtonLink>
                        {!is_current_week && (
                            <ButtonLink variant="plain" href="/calendar">
                                Minggu ini
                            </ButtonLink>
                        )}
                        <ButtonLink variant="plain" href={`/calendar?week=${next_week}`}>
                            Minggu berikutnya
                        </ButtonLink>
                    </nav>
                </div>
                {isEmpty && (
                    <div className="flex flex-col items-start gap-3 py-4">
                        <p className="max-w-[44ch] text-lead">
                            Belum ada video di minggu ini. Jadwalkan konten yang sudah lolos Review.
                        </p>
                        <ButtonLink variant="plain" href="/contents?status=review">
                            Buka konten di Review
                        </ButtonLink>
                    </div>
                )}
                <ol>
                    {days.map(({ date, contents }) => (
                        <li
                            key={date}
                            aria-current={date === today ? 'date' : undefined}
                            className="grid gap-x-10 gap-y-3 border-t border-hair py-5 lg:grid-cols-[17rem_minmax(0,1fr)]"
                        >
                            <div className={date === today ? 'self-start border-l-3 border-mark pl-3' : 'self-start'}>
                                <p className="font-semibold">
                                    {formatDayName(date)}
                                    {date === today && ', hari ini'}
                                </p>
                                <p className="text-sm text-muted">{formatDate(date)}</p>
                            </div>
                            {contents.length > 0 ? (
                                <Entries entries={contents} />
                            ) : (
                                <p className="text-muted">Kosong</p>
                            )}
                        </li>
                    ))}
                </ol>
            </section>
        </div>
    );
}

Index.layout = AppLayout;
