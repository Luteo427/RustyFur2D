# CompressedTexture3D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture3D](type-Texture3D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CompressedTexture3D.xml)

Текстура с 3 измерениями, опционально сжатая.

[CompressedTexture3D](type-CompressedTexture3D.md) — это сжатый VRAM аналог [ImageTexture3D](type-ImageTexture3D.md). Расширение файла для файлов [CompressedTexture3D](type-CompressedTexture3D.md) — `.ctex3d`. Этот формат файла является внутренним для Godot; он создается путем импорта других форматов изображений с помощью системы импорта.
[CompressedTexture3D](type-CompressedTexture3D.md) использует сжатие VRAM, что позволяет сократить использование памяти на GPU при рендеринге текстуры. Это также сокращает время загрузки, поскольку текстуры, сжатые VRAM, загружаются быстрее по сравнению с текстурами, использующими сжатие без потерь. Сжатие VRAM может демонстрировать заметные артефакты и предназначено для использования при 3D-рендеринге, а не 2D.
См. [Texture3D](type-Texture3D.md) для общего описания 3D-текстур.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-66c9e7d70dcb2c"></a>

### `load(path: String) → int`

[compressed_texture.cpp, строка 523](../source/scene/7be2bfe6e3f5b0.html#f24)

Перечисление результата `Error`

Загружает текстуру из указанного `path`.

## Свойства

<a id="entry-7bcbe746398228"></a>

### `load_path`

Тип `String` · Запись `load` · Чтение `get_load_path` · По умолчанию `""`

Путь к файлу [CompressedTexture3D](type-CompressedTexture3D.md) к файлу `.ctex3d`.

## Дополнительные методы в дампе Windows

<a id="entry-7c3cef8a8f44aa"></a>

### `get_load_path() → String`

[compressed_texture.cpp, строка 560](../source/scene/7be2bfe6e3f5b0.html#f25)

Возвращает значение свойства `load_path`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/compressed_texture.cpp](../source/scene/7be2bfe6e3f5b0.html)
