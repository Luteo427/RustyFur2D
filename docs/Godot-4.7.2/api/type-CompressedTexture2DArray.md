# CompressedTexture2DArray

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [CompressedTextureLayered](type-CompressedTextureLayered.md) → [TextureLayered](type-TextureLayered.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CompressedTexture2DArray.xml)

Массив двумерных текстур, опционально сжатых.

Массив текстур, загружаемый из файла `.ctexarray`. Этот формат файла является внутренним для Godot; он создается путем импорта других форматов изображений с помощью системы импорта. [CompressedTexture2DArray](type-CompressedTexture2DArray.md) может использовать один из 4 методов сжатия:
-Lossless (WebP или PNG, несжатые на GPU)
- Lossy (WebP, несжатые на GPU)
- VRAM Compressed (сжатые на GPU)
- VRAM Uncompressed (сжатые на GPU)
- Basis Universal (сжатые на GPU. Меньшие размеры файлов, чем VRAM Compressed, но медленнее сжимаются и качество ниже, чем VRAM Compressed)
Только **VRAM Compressed** на самом деле уменьшает использование памяти на GPU. Методы сжатия **Lossless** и **Lossy** уменьшат требуемое хранилище на диске, но они не уменьшат использование памяти на GPU, поскольку текстура отправляется на GPU несжатой.
Использование **VRAM Compressed** также сокращает время загрузки, поскольку текстуры, сжатые VRAM, загружаются быстрее по сравнению с текстурами, использующими сжатие без потерь или с потерями. Сжатие VRAM может демонстрировать заметные артефакты и предназначено для использования для 3D-рендеринга, а не 2D.
Общее описание массивов текстур см. в [Texture2DArray](type-Texture2DArray.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Реализация в исходниках

- [scene/resources/compressed_texture.h](../source/scene/121aca40534230.html)
