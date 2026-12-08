import { Form, Head } from '@inertiajs/react';

interface Product {
    id: number;
    sku: string;
    name: string;
    price: string;
    is_active: boolean;
}

interface Props {
    products: Product[];
}

export default function Index({ products }: Props) {
    return (
        <>
            <Head title="Produtos" />

            <div className="mx-auto max-w-3xl p-8">
                <h1 className="mb-6 text-2xl font-semibold">Produtos</h1>

                <Form
                    action="/products"
                    method="post"
                    resetOnSuccess
                    className="mb-8 flex flex-col gap-4 rounded-lg border border-zinc-200 p-6"
                >
                    {({ errors, processing }) => (
                        <>
                            <div>
                                <label htmlFor="sku" className="mb-1 block text-sm font-medium">
                                    SKU
                                </label>
                                <input
                                    id="sku"
                                    name="sku"
                                    type="text"
                                    className="w-full rounded border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.sku && <p className="mt-1 text-sm text-red-600">{errors.sku}</p>}
                            </div>

                            <div>
                                <label htmlFor="name" className="mb-1 block text-sm font-medium">
                                    Nome
                                </label>
                                <input
                                    id="name"
                                    name="name"
                                    type="text"
                                    className="w-full rounded border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.name && <p className="mt-1 text-sm text-red-600">{errors.name}</p>}
                            </div>

                            <div>
                                <label htmlFor="price" className="mb-1 block text-sm font-medium">
                                    Preço
                                </label>
                                <input
                                    id="price"
                                    name="price"
                                    type="text"
                                    placeholder="49.90"
                                    className="w-full rounded border border-zinc-300 px-3 py-2 text-sm"
                                />
                                {errors.price && <p className="mt-1 text-sm text-red-600">{errors.price}</p>}
                            </div>

                            <button
                                type="submit"
                                disabled={processing}
                                className="self-start rounded bg-zinc-900 px-4 py-2 text-sm font-medium text-white hover:bg-zinc-800 disabled:opacity-50"
                            >
                                {processing ? 'Salvando...' : 'Salvar produto'}
                            </button>
                        </>
                    )}
                </Form>

                <ul className="flex flex-col gap-2">
                    {products.map((product) => (
                        <li
                            key={product.id}
                            className="flex items-center justify-between rounded border border-zinc-200 px-4 py-3 text-sm"
                        >
                            <div>
                                <span className="font-mono text-xs text-zinc-500">{product.sku}</span>
                                <span className="ml-3 font-medium">{product.name}</span>
                            </div>
                            <span className="font-semibold">R$ {product.price}</span>
                        </li>
                    ))}
                </ul>
            </div>
        </>
    );
}
