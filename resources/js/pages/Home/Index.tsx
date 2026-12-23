import { Form, Head } from '@inertiajs/react';

export default function Index() {
    return (
        <main className="mx-auto flex max-w-3xl flex-col items-start gap-4 px-6 py-8">
            <Head title="Beranda" />

            <h1 className="text-2xl font-semibold">Beranda</h1>
            <p>Anda sudah masuk ke AFFIX.</p>

            <Form action="/sign-out" method="post">
                {({ processing }) => (
                    <button
                        type="submit"
                        disabled={processing}
                        className="min-h-11 rounded border border-neutral-500 px-4 font-medium focus-visible:outline-2 focus-visible:outline-offset-2 disabled:opacity-60"
                    >
                        Keluar
                    </button>
                )}
            </Form>
        </main>
    );
}
