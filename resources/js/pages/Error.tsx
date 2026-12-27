import { Head, Link } from '@inertiajs/react';

import { PageHeader } from '@/components/ui/page-header';

interface Props {
    error: {
        status: number;
    };
}

const messages: Record<number, string> = {
    403: 'Akses ditolak. Muat ulang halaman, lalu coba lagi.',
    404: 'Halaman tidak ditemukan. Periksa alamatnya.',
    409: 'Halaman ini tidak berlaku lagi untuk status kontennya. Kembali, lalu muat ulang.',
    429: 'Terlalu banyak permintaan. Tunggu sebentar, lalu coba lagi.',
};

export default function Error({ error }: Props) {
    const message = messages[error.status] ?? 'Terjadi kesalahan. Coba lagi sebentar lagi.';

    return (
        <main className="flex min-h-svh flex-col items-start justify-center gap-6 px-5 py-8 md:px-10">
            <Head title={`Kesalahan ${error.status}`} />

            <PageHeader title={`Kesalahan ${error.status}`}>{message}</PageHeader>
            <Link href="/" className="flex min-h-11 items-center font-semibold underline underline-offset-8">
                Buka Beranda
            </Link>
        </main>
    );
}
