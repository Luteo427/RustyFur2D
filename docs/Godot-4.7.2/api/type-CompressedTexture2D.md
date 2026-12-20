# CompressedTexture2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CompressedTexture2D.xml)

Текстура с 2 измерениями, опционально сжатая.

Текстура, загружаемая из файла `.ctex`. Этот формат файла является внутренним для Godot; он создается путем импорта других форматов изображений с помощью системы импорта. [CompressedTexture2D](type-CompressedTexture2D.md) может использовать один из 4 методов сжатия (включая отсутствие какого-либо сжатия):
- Lossless (WebP or PNG, uncompressed on the GPU)
- Lossy (WebP, несжатый на GPU)
- VRAM Compressed (сжатый на GPU)
- VRAM Uncompressed (сжатый на GPU)
- Basis Universal (сжатый на GPU. Меньшие размеры файлов, чем VRAM Compressed, но медленнее сжимается и имеет более низкое качество, чем VRAM Compressed)
Только **VRAM Compressed** на самом деле уменьшает использование памяти на GPU. Методы сжатия **Lossless** и **Lossy** уменьшат требуемое хранилище на диске, но они не уменьшат использование памяти на GPU, поскольку текстура отправляется на GPU в несжатом виде.
Использование **VRAM Compressed** также сокращает время загрузки, поскольку текстуры, сжатые VRAM, загружаются быстрее по сравнению с текстурами, использующими сжатие без потерь или с потерями. Сжатие VRAM может демонстрировать заметные артефакты и предназначено для использования при 3D-рендеринге, а не 2D.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-66c9e7d70dcb2c"></a>

### `load(path: String) → int`

[compressed_texture.cpp, строка 132](../source/scene/7be2bfe6e3f5b0.html#f6)

Перечисление результата `Error`

Загружает текстуру из указанного `path`.

## Свойства

<a id="entry-7bcbe746398228"></a>

### `load_path`

Тип `String` · Запись `load` · Чтение `get_load_path` · По умолчанию `""`

Путь к файлу [CompressedTexture2D](type-CompressedTexture2D.md) к файлу `.ctex`.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для CompressedTexture2D.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

## Дополнительные методы в дампе Windows

<a id="entry-7c3cef8a8f44aa"></a>

### `get_load_path() → String`

[compressed_texture.cpp, строка 199](../source/scene/7be2bfe6e3f5b0.html#f7)

Возвращает значение свойства `load_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/compressed_texture.cpp](../source/scene/7be2bfe6e3f5b0.html)
