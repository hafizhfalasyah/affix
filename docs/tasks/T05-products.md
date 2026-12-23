# T05: Products and material

**Requires**: T02, T04
**Read**: `docs/spec/01-features.md` F1 and F11; `docs/spec/02-database.md` tables `products`, `media_files`, `costs`, and Data rules
**Framework skills**: `validation-and-input`, `database-and-models`, `inertia-frontend`, `testing-laravel-rust-apps`
**UI task**: yes. Design depth: standard

## Scope
- List, add, edit, and archive products. Facts are entered as lists of colors, materials, sizes, and features.
- Upload JPG, PNG, or WebP photos, up to 10 MB each and 8 per product.
- Show commission per order live while price and percent are typed.
- Explain each material source. `purchased` asks for the price and records the cost in the same transaction.
- When the source is `none`, explain how to get material.

## Done when
- File content is verified, not only its extension.
- Photos are unreachable without sign-in.
- Saving a product again does not duplicate its purchase cost.
- A product with contents cannot be deleted.
- Validation errors appear beside their fields.

## Manual check
1. Open Produk, add one real product, and upload 2 photos.
2. Set the material source to purchased and enter the price.
3. Reopen it and confirm the data.

## Out of scope
Ideas and scoring.
