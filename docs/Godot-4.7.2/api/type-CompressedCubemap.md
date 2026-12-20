# CompressedCubemap

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CompressedTextureLayered](type-CompressedTextureLayered.md) → [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CompressedCubemap.xml)

Опционально сжатая [Cubemap](type-Cubemap.md).

Кубическая карта, загруженная из файла `.ccube`. Этот формат файла является внутренним для Godot; он создается путем импорта других форматов изображений с помощью системы импорта. [CompressedCubemap](type-CompressedCubemap.md) может использовать один из 4 методов сжатия:
-Lossless (WebP или PNG, несжатый на GPU)
- Lossy (WebP, несжатый на GPU)
- VRAM Compressed (сжато на GPU)
- VRAM Uncompressed (несжато на GPU)
-Basis Universal (сжато на GPU. Меньшие размеры файлов, чем VRAM Compressed, но сжимается медленнее и качество ниже, чем VRAM Compressed)
Только **VRAM Compressed** на самом деле уменьшает использование памяти на GPU. Методы сжатия **Lossless** и **Lossy** уменьшат требуемое хранилище на диске, но они не уменьшат использование памяти на GPU, поскольку текстура отправляется на GPU в несжатом виде.
Использование **VRAM Compressed** также сокращает время загрузки, поскольку текстуры, сжатые VRAM, загружаются быстрее по сравнению с текстурами, использующими сжатие без потерь или с потерями. Сжатие VRAM может вызывать заметные артефакты и предназначено для использования в 3D-рендеринге, а не в 2D.
Общее описание кубических карт см. в разделе [Cubemap](type-Cubemap.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [scene/resources/compressed_texture.h](../source/scene/121aca40534230.html)
