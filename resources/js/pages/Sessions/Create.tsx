import { Form, Head } from '@inertiajs/react';

const inputClass =
    'min-h-11 rounded border border-neutral-500 bg-transparent px-3 focus-visible:outline-2 focus-visible:outline-offset-2';

export default function Create() {
    return (
        <main className="mx-auto flex min-h-screen max-w-sm flex-col justify-center gap-6 px-6 py-8">
            <Head title="Masuk" />

            <h1 className="text-2xl font-semibold">Masuk ke AFFIX</h1>

            <Form action="/sign-in" method="post" resetOnError={['password']} className="flex flex-col gap-4">
                {({ errors, processing }) => (
                    <>
                        <div className="flex flex-col gap-1">
                            <label htmlFor="email">Email</label>
                            <input
                                id="email"
                                name="email"
                                type="email"
                                autoComplete="username"
                                required
                                aria-invalid={errors.email !== undefined}
                                aria-describedby="email-error"
                                className={inputClass}
                            />
                            <p id="email-error" role="alert" className="text-sm text-red-700 dark:text-red-300">
                                {errors.email}
                            </p>
                        </div>

                        <div className="flex flex-col gap-1">
                            <label htmlFor="password">Kata sandi</label>
                            <input
                                id="password"
                                name="password"
                                type="password"
                                autoComplete="current-password"
                                required
                                aria-invalid={errors.password !== undefined}
                                aria-describedby="password-error"
                                className={inputClass}
                            />
                            <p id="password-error" role="alert" className="text-sm text-red-700 dark:text-red-300">
                                {errors.password}
                            </p>
                        </div>

                        <button
                            type="submit"
                            disabled={processing}
                            className="min-h-11 rounded bg-neutral-900 px-4 font-medium text-white focus-visible:outline-2 focus-visible:outline-offset-2 disabled:opacity-60 dark:bg-neutral-100 dark:text-neutral-900"
                        >
                            {processing ? 'Memeriksa…' : 'Masuk'}
                        </button>
                    </>
                )}
            </Form>
        </main>
    );
}
