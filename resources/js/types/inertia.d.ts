import '@inertiajs/core';

declare module '@inertiajs/core' {
    interface InertiaConfig {
        sharedPageProps: {
            owner: { name: string } | null;
        };
    }
}
