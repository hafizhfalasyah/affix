import { Head, Link } from '@inertiajs/react';

interface Props {
    error: {
        status: number;
    };
}

const messages: Record<number, string> = {
    403: 'Akses ditolak. Muat ulang halaman, lalu coba lagi.',
    404: 'Halaman tidak ditemukan. Periksa alamatnya.',
    429: 'Terlalu banyak permintaan. Tunggu sebentar, lalu coba lagi.',
};

export default function Error({ error }: Props) {
    const message = messages[error.status] ?? 'Terjadi kesalahan. Coba lagi sebentar lagi.';

    return (
        <main className="mx-auto flex min-h-screen max-w-sm flex-col items-start justify-center gap-4 px-6 py-8">
            <Head title={`Kesalahan ${error.status}`} />

            <h1 className="text-2xl font-semibold">Kesalahan {error.status}</h1>
            <p>{message}</p>
            <Link
                href="/"
                className="flex min-h-11 items-center underline focus-visible:outline-2 focus-visible:outline-offset-2"
            >
                Buka Beranda
            </Link>
        </main>
    );
}
